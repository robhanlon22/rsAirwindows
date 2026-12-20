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
    // Each case contains a full-rate section, one of a pair,
    // and one of three rotating sections.
    if !matches!(name, "EQ" | "CStrip") {
        let lanes: &[&str] = if name == "VoiceTrick" {
            &[""]
        } else {
            &["L", "R"]
        };
        for &side in lanes {
            let local = if name == "Capacitor2" { side } else { "" };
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
                        &format!(
                            "{{ PoleDelay pole({state},{tap},{coef},getSampleRate()); {line} }}"
                        ),
                    )?;
                }
            }
        }
    }
    Ok(())
}

fn strip(name: &str, source: &mut String, bank: &str, coefficients: &[&str]) -> io::Result<()> {
    let mut before = String::new();
    let mut after = String::new();
    let capacitor = bank == "Capacitor";
    let mut setup = String::new();
    let mut idle = String::new();
    for &coef in coefficients {
        writeln!(
            before,
            "static ControlRamp {coef}Ramp;
             if (engage{bank}) {coef}Ramp.follow({coef},int(getSampleRate()*0.002));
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
             idle{bank}{ch}.advance(engage{bank},inputSample{ch},{{{}}});",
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
         double mix{bank}=fade{bank}.follow(engage{bank},getSampleRate());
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
            "static BypassFade fade;
         static ControlRamp frequency;
         double mix=fade.follow(iirAmount>0.,getSampleRate());
         if (iirAmount>0.) frequency.follow(iirAmount,int(getSampleRate()*0.002));
         if (mix>0.) {{
             double iirAmount=frequency.current;
             double l=inputSampleL,r=inputSampleR;
             double gain=1.;
             if(getSampleRate()!=44100. && iirAmount<1.) {{
                const double scale=44100./getSampleRate(), k=iirAmount/(2.-iirAmount);
                const double z=scale/tan(M_PI*.25*scale);
                const double d=sqrt(1.+k*k*(1.-z*z));
                gain=(1.-k)/(d-k*scale);
                iirAmount=2.*k*scale/(d+k*scale);
             }}
             PoleDelay leftPole(iirSampleL,l,iirAmount,44100.);
             PoleDelay rightPole(iirSampleR,r,iirAmount,44100.);
             {block}
             inputSampleL=l-(l-inputSampleL*gain)*mix;
             inputSampleR=r-(r-inputSampleR*gain)*mix;
         }} else {{ iirSampleL=iirSampleR=0.; frequency.loaded=false; }}"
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
    let saved = fields
        .iter()
        .enumerate()
        .map(|(i, x)| {
            write!(copy, "saved[{i}]={x};").expect("write to string");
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
        bool triggered = highestSample>threshold;
        if (triggered && !previous && opening>=1.) {{
            {copy}
            releaseBand=currentBand;
            opening=0.;
        }}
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
            opening=fmin(1.,opening+2000./hz);
            inputSampleL=inputSampleL*opening+oldL*(1.-opening);
            inputSampleR=inputSampleR*opening+oldR*(1.-opening);
        }}
        static ControlRamp wetRamp;
        const double targetWet=wet;
        double wet=wetRamp.follow(targetWet,int(hz*0.002));
        "
        ),
    );
    Ok(())
}
