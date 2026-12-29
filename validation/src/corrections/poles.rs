//! Leave the upstream filter statements and rotation intact. Adjust
//! their incoming delays and retain the outgoing bank during bypass.
use super::{blocks, replace, source_changed, unique_offset};
use std::{fmt::Write as _, io};

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "EQ" | "CStrip"
            | "CStrip2"
            | "Density3"
            | "Capacitor"
            | "Capacitor2"
            | "VoiceTrick"
            | "Gatelinked"
            | "Gatelope"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    if !applies(name) {
        return Ok(());
    }
    match name {
        "Gatelinked" | "Gatelope" => return gate(name, source),
        "Density3" => return density(name, source),
        "EQ" | "CStrip" => {
            replace(
                name,
                source,
                "(((G*G*1570.0)+30.0)*1.0)/overallscale",
                1,
                "(((G*G*1570.0)+30.0)*1.0)/44100.",
            )?;
            strip(name, source, "Highpass", &["iirAmountD"])?;
            strip(name, source, "Lowpass", &["iirAmountC"])?;
        }
        "CStrip2" => strip(
            name,
            source,
            "Capacitor",
            &["highpassAmount", "lowpassAmount"],
        )?,
        _ => {}
    }
    if matches!(name, "EQ" | "CStrip" | "CStrip2") {
        strip_tone(name, source)?;
    }
    // Each case contains a full-rate section, one of a pair,
    // and one of three rotating sections.
    if !matches!(name, "EQ" | "CStrip") {
        // The standalone Capacitors rotate once per host frame. A zero
        // warp keeps PoleDelay's closed-filter release without retuning.
        let rate = match name {
            "Capacitor" | "Capacitor2" => "44100.",
            _ => "getSampleRate()",
        };
        let lanes: &[&str] = if name == "VoiceTrick" {
            &[""]
        } else {
            &["L", "R"]
        };
        for &side in lanes {
            let local = if name == "Capacitor2" { side } else { "" };
            if name == "Capacitor2" {
                for pass in ["lowpass", "highpass"] {
                    let amount = format!("{pass}BaseAmount * dielectricScale{side}");
                    replace(name, source, &amount, 1, &format!("fmin(1.5, {amount})"))?;
                }
            }
            for (code, occurrences) in [('A', 6), ('B', 3), ('C', 3), ('D', 2), ('E', 2), ('F', 2)]
            {
                for (filter, amount, op) in
                    [("Highpass", "highpass", "-="), ("Lowpass", "lowpass", "=")]
                {
                    if name == "VoiceTrick" && filter == "Highpass" {
                        continue;
                    }
                    let state = format!("iir{filter}{code}{side}");
                    let coef = format!("{amount}Amount{local}");
                    let feedback = if name == "CStrip2" {
                        format!("(1.0-{coef})")
                    } else {
                        format!("inv{filter}{local}")
                    };
                    let tap = format!("inputSample{side}");
                    let line = format!(
                        "{state} = ({state} * {feedback}) + ({tap} * {coef}); {tap} {op} {state};"
                    );
                    replace(
                        name,
                        source,
                        &line,
                        occurrences,
                        &format!("{{ PoleDelay pole({state},{tap},{coef},{rate}); {line} }}"),
                    )?;
                }
            }
        }
    }
    Ok(())
}

// The crossover and its treble detector also stop at a flat EQ. Account for
// their silent intervals independently of the input and output cut filters.
fn strip_tone(name: &str, source: &mut String) -> io::Result<()> {
    let mut idle = String::new();
    for ch in ['L', 'R'] {
        let mut states = vec![];
        for section in ["High", "Low"] {
            for suffix in ["", "A", "B", "C", "D", "E"] {
                states.push(format!("&iir{section}Sample{ch}{suffix}"));
            }
        }
        for phase in 'A'..='C' {
            states.push(format!("&triplet{ch}{phase}"));
        }
        // In the first two strips this sample keeps moving during bypass.
        if name == "CStrip2" {
            states.push(format!("&lastSample{ch}"));
        }
        writeln!(
            idle,
            "static StripIdle idleTone{ch};
             idleTone{ch}.advance(engageEQ,inputSample{ch},{{{}}});",
            states.join(",")
        )
        .expect("write to string");
    }
    let marker = "if (fabs(inputSampleL)<1.18e-23)";
    source.insert_str(unique_offset(name, source, marker)?, &idle);
    Ok(())
}

fn strip(name: &str, source: &mut String, bank: &str, coefficients: &[&str]) -> io::Result<()> {
    let mut before = String::new();
    let mut after = String::new();
    let capacitor = bank == "Capacitor";
    let mut setup = String::new();
    let distance = match bank {
        "Highpass" => "G",
        "Lowpass" => "1.-D",
        _ => "fmax(1.-F,G)",
    };
    let mut idle = format!("const double target{bank}=consoleEngagement({distance});\n");
    for &coef in coefficients {
        writeln!(
            before,
            "static ControlRamp {coef}Ramp;
             if (target{bank}>0.) {{
                const double old={coef}Ramp.current;
                const double next=target{bank}<priorMix{bank}
                     ? old + ({coef}-old)*(target{bank}/priorMix{bank}) : {coef};
                {coef}Ramp.follow(next,int(getSampleRate()*0.002));
             }}
             if (mix{bank} == 0.) {coef}Ramp.loaded=false;"
        )
        .expect("write to string");
        writeln!(setup, "double {coef} = {coef}Ramp.current;").expect("write to string");
    }
    for ch in ['L', 'R'] {
        let mut states = Vec::new();
        if capacitor {
            for pass in ["Lowpass", "Highpass"] {
                for code in 'A'..='F' {
                    states.push(format!("&iir{pass}{code}{ch}"));
                }
            }
        } else {
            let pass = bank.to_ascii_lowercase();
            let amount = coefficients[0];
            for code in [
                "AA", "BA", "CA", "DA", "AB", "BB", "CB", "DB", "E", "F", "G",
            ] {
                if bank == "Highpass" && code == "G" {
                    continue;
                }
                let state = format!("{pass}Sample{ch}{code}");
                let declaration = format!(
                    "PoleDelay delay{state}({state},inputSample{ch},{amount},getSampleRate());\n"
                );
                let start = format!("{state} = ({state} * (1");
                let i = unique_offset(name, source, &start)?;
                source.insert_str(i, &declaration);
                states.push(format!("&{state}"));
            }
        }
        writeln!(
            idle,
            "static StripIdle idle{bank}{ch};
             idle{bank}{ch}.advance(target{bank}>0.,inputSample{ch},{{{}}});",
            states.join(",")
        )
        .expect("write to string");
        writeln!(setup, "double prior{ch} = inputSample{ch};").expect("write to string");
        writeln!(
            after,
            "inputSample{ch} = inputSample{ch}*mix{bank}+prior{ch}*(1.-mix{bank});"
        )
        .expect("write to string");
    }
    let marker = "if (fabs(inputSampleL)<1.18e-23)";
    source.insert_str(unique_offset(name, source, marker)?, &idle);
    let guard = format!("if (engage{bank})");
    let index = unique_offset(name, source, &guard)? + guard.len();
    let tail = source[index..].trim_start();
    if !tail.starts_with('{') {
        return Err(source_changed(name, "missing strip filter body"));
    }
    let header = source[index - guard.len()..source.len() - tail.len() + 1].to_owned();
    blocks(name, source, &header, 1, |_, body| {
        Ok(format!(
            "static BypassFade fade{bank};
         const double priorMix{bank}=fade{bank}.value;
         double mix{bank}=fade{bank}.follow(target{bank},getSampleRate());
         {before}
         if (mix{bank}>0.) {{ {setup} {body} {after} }}"
        ))
    })
}

fn density(name: &str, source: &mut String) -> io::Result<()> {
    replace(name, source, "pow(B,3)/overallscale", 1, "pow(B,3)")?;
    replace(
        name,
        source,
        "if (iirAmount == 0.0) {iirSampleL = 0.0; iirSampleR = 0.0;}",
        1,
        "",
    )?;
    let first = unique_offset(name, source, "iirSampleL = (iirSampleL *")?;
    let last = "inputSampleR -= iirSampleR;";
    let end = unique_offset(name, source, last)? + last.len();
    let block = source
        .get(first..end)
        .ok_or_else(|| source_changed(name, "missing density block"))?;
    source.replace_range(
        first..end,
        &format!(
            "static ControlRamp frequency;
         const double target=iirAmount;
         {{
             double iirAmount=frequency.follow(target,int(getSampleRate()*0.002));
             double gain=1.;
             if(getSampleRate()!=44100. && iirAmount<1.) {{
                const double scale=44100./getSampleRate(), k=iirAmount/(2.-iirAmount);
                const double z=scale/tan(M_PI*.25*scale);
                const double d=sqrt(1.+k*k*(1.-z*z));
                gain=(1.-k)/(d-k*scale);
                if(iirAmount>=2.e-5)iirAmount=2.*k*scale/(d+k*scale);
             }}
             if(frequency.current<2.e-5) {{
                 PoleDelay leftPole(iirSampleL,inputSampleL,iirAmount,getSampleRate());
                 PoleDelay rightPole(iirSampleR,inputSampleR,iirAmount,getSampleRate());
                 {block}
             }} else {{ {block} }}
             inputSampleL*=gain;
             inputSampleR*=gain;
         }}"
        ),
    );
    Ok(())
}

// Run the original release branch on a snapshot when the gate opens.
// The two envelopes use the same lane and input, but only the incoming
// envelope can see the new attack.
fn gate(name: &str, source: &mut String) -> io::Result<()> {
    let rate = if name == "Gatelinked" {
        "GetSampleRate()"
    } else {
        "getSampleRate()"
    };
    let start = unique_offset(name, source, "if (flip)")?;
    let end = unique_offset(name, source, "//done full gated envelope")?;
    let mut body = source[start..end].to_owned();
    replace(
        name,
        &mut body,
        "if (highestSample > threshold)",
        2,
        "if (open)",
    )?;
    let mut fields = vec![String::from("treblefreq"), String::from("bassfreq")];
    for lane in ["A", "B"] {
        for side in ["L", "R"] {
            for pass in ["Low", "High"] {
                fields.push(format!("iir{pass}pass{lane}{side}"));
            }
        }
    }
    for band in ["trebledecay", "bassdecay"] {
        replace(name, source, &format!("{band} /= overallscale;"), 1, "")?;
        replace(
            name,
            source,
            &format!("{band} += 1.0;"),
            1,
            &format!("{band}=pow(1.+{band},1./overallscale);"),
        )?;
    }
    let args = fields
        .iter()
        .map(|x| format!("double &{x}"))
        .collect::<Vec<_>>()
        .join(",");
    let mut copy = String::new();
    let mut restore = String::new();
    let saved = fields
        .iter()
        .enumerate()
        .map(|(i, x)| {
            write!(copy, "saved[{i}]={x};").expect("write to string");
            write!(restore, "{x}=saved[{i}];").expect("write to string");
            format!("saved[{i}]")
        })
        .collect::<Vec<_>>()
        .join(",");
    let current = fields.join(",");
    source.replace_range(
        start..end,
        &format!(
            r"
        const double hz={rate};
        static bool previous=false;
        struct History {{double state[4][9]={{}};}};
        static History currentBand,releaseBand;
        static double opening=1., saved[10]={{}};
        static double previousThreshold=0.;
        bool triggered = highestSample>threshold;
        if (triggered && !previous && opening>=1.) {{
            double tail=0.;
            for (int ch:{{0,2}}) for (int j=0;j<9;j++) {{
                double low=currentBand.state[ch][j], high=currentBand.state[ch+1][j];
                double level=highestSample>previousThreshold ?
                    fabs(low-high) : fmax(fabs(low),fabs(high));
                tail=fmax(tail,level);
            }}
            const double u=std::clamp(tail*1.e6-1.,0.,1.);
            opening=1.-u*u*(3.-2.*u);
            if (opening<1.) {{
                {copy}
                releaseBand=currentBand;
            }}
        }}
        static bool returning=false;
        if (triggered) returning=false;
        else if (opening<1. && highestSample>previousThreshold) returning=true;
        previousThreshold=threshold;
        previous=triggered;
        auto runGate=[&](History& history,bool open,double &inputSampleL,double &inputSampleR,{args}) {{
            double* lane[]={{&iirLowpassAL,&iirHighpassAL,&iirLowpassAR,&iirHighpassAR,
                            &iirLowpassBL,&iirHighpassBL,&iirLowpassBR,&iirHighpassBR}};
            const int start=flip?0:4;
            const int age=int(2.*overallscale);
            const double frac=2.*overallscale-age;
            for(int i=0;i<4;++i){{
                auto& values=history.state[i];
                if(open)for(auto& value:values)value=i==0?inputSampleL:i==2?inputSampleR:0.;
                const double prev=values[age-1];
                *lane[start+i]=prev+(values[age]-prev)*frac;
            }}
            {body}
            for(int i=0;i<4;++i){{
                auto& values=history.state[i];
                for(int k=8;k>0;--k)values[k]=values[k-1];
                values[0]=*lane[start+i];
            }}
        }};
        runGate(currentBand,triggered,inputSampleL,inputSampleR,{current});
        if (opening<1.) {{
            double oldL=drySampleL,oldR=drySampleR;
            runGate(releaseBand,false,oldL,oldR,{saved});
            opening=returning ? fmax(0.,opening-2000./hz) : fmin(1.,opening+2000./hz);
            inputSampleL=inputSampleL*opening+oldL*(1.-opening);
            inputSampleR=inputSampleR*opening+oldR*(1.-opening);
            if (opening==0.) {{
                {restore}
                currentBand=releaseBand;
                opening=1.;
            }}
        }}
        static ControlRamp wetRamp;
        const double targetWet=wet;
        double wet=wetRamp.follow(targetWet,int(hz*0.002));
        "
        ),
    );
    Ok(())
}
