//! Reproduce the transition policies around the upstream processing stages.
//! The renderer starts a new process for each effect and sample rate.
use super::{check_occurrences, replace, source_changed, unique_offset};
use std::{fmt::Write as _, io};

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "BitShiftGain"
            | "Balanced"
            | "BitShiftPan"
            | "BitDualPan"
            | "Inflamer"
            | "Console0Channel"
            | "Console0Buss"
            | "ConsoleLAChannel"
            | "ConsoleMCChannel"
            | "ConsoleMDChannel"
            | "IronOxideClassic"
            | "IronOxideClassic2"
            | "IronOxide5"
            | "EveryTrim"
            | "HermeTrim"
            | "BussColors4"
            | "SampleDelay"
            | "SampleUndelay"
            | "Apicolypse"
            | "Calibre"
            | "Elation"
            | "Cider"
            | "Crystal"
            | "Luxor"
            | "Neverland"
            | "Precious"
            | "DeNoise"
            | "DeCrackle"
            | "ToTape7"
            | "ToTape7Mono"
            | "ToTape8"
            | "ToTape8Mono"
            | "ToTape9"
            | "ToTape9Mono"
            | "Fracture2"
            | "Huge"
            | "Donut"
            | "Hypersoft"
            | "Zoom"
            | "Tube"
            | "Tube2"
            | "DeRez4"
            | "DeRez5"
            | "ConsoleX3"
            | "ConsoleX3Mono"
            | "Dynamics3"
            | "Dynamics3Mono"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    let input = "double inputSampleL = *in1;";
    match name {
        "BitShiftGain" | "Balanced" => {
            let marker = if name == "Balanced" {
                input
            } else {
                "*out1 = *in1 * gain;"
            };
            replace(
                name,
                source,
                marker,
                1,
                &format!(
                    "static ControlRamp shift[5];
                double moving=log2(gain);
                for(auto &stage:shift) moving=stage.follow(moving,int(getSampleRate()*0.0004));
                double gain=exp2(moving);
                {marker}"
                ),
            )
        }
        "BitShiftPan" => smooth(name, source, "*out1 = *in1 * gainL;", &["gainL", "gainR"]),
        "BitDualPan" => smooth(
            name,
            source,
            "double monoL = *in1;",
            &["LgainL", "LgainR", "RgainL", "RgainR"],
        ),
        "Inflamer" => smooth(
            name,
            source,
            input,
            &["gain", "negacurve", "curve", "effectOut"],
        ),
        "Console0Channel" | "Console0Buss" | "ConsoleLAChannel" | "ConsoleMCChannel"
        | "ConsoleMDChannel" => smooth(name, source, input, &["gainL", "gainR"]),
        "EveryTrim" | "HermeTrim" => smooth(
            name,
            source,
            "inputSampleL = *in1;",
            &["leftgain", "rightgain", "midgain", "sidegain"],
        ),
        "IronOxideClassic" | "IronOxideClassic2" | "IronOxide5" => oxide(name, source),
        "BussColors4" => colors(name, source),
        "EveryConsole" => {
            let start = unique_offset(name, source, "switch (console)")?;
            let end = unique_offset(name, source, "if (outTrim != 1.0)")?;
            let shape = &source[start..end];
            source.replace_range(
                start..end,
                &format!(
                    "static SettingFade mode; mode.follow(console,getSampleRate());
                 auto transfer=[&](int console,double &inputSampleL,double &inputSampleR) {{
                    {shape}
                 }};
                 double secondL=inputSampleL,secondR=inputSampleR;
                 transfer(mode.a,inputSampleL,inputSampleR);
                 if(mode.a!=mode.b) {{
                    transfer(mode.b,secondL,secondR);
                    inputSampleL=inputSampleL*(1.-mode.mix)+secondL*mode.mix;
                    inputSampleR=inputSampleR*(1.-mode.mix)+secondR*mode.mix;
                 }}
                "
                ),
            );
            Ok(())
        }
        "LRConvolve3" => {
            let start = unique_offset(name, source, "double carrier = inputSampleL;")?;
            let assign = "inputSampleL = inputSampleR = carrier;";
            let end = unique_offset(name, source, assign)?;
            let path = &source[start..end];
            source.replace_range(
                start..end + assign.len(),
                &format!(
                    "static SettingFade choice; choice.follow(int(channel>0.5),getSampleRate());
                 static double other=0.;
                 auto gate=[&](double channel,double &iirSample){{
                    {path}
                    return carrier;
                 }};
                 double y[2]={{gate(0.,iirSample),gate(1.,other)}};
                 inputSampleL=inputSampleR=y[choice.a]*(1.-choice.mix)+y[choice.b]*choice.mix;
                "
                ),
            );
            Ok(())
        }
        "SampleDelay" | "SampleUndelay" => sample_delay(name, source),
        "Apicolypse" | "Calibre" | "Elation" | "Cider" | "Crystal" | "Luxor" | "Neverland"
        | "Precious" => {
            smooth(
                name,
                source,
                "double inputSampleL = *in1;",
                if name == "Elation" {
                    &[
                        "sqdrive",
                        "indrive",
                        "outlevel",
                        "wet",
                        "compthreshold",
                        "recoveryspd",
                    ]
                } else {
                    &["sqdrive", "indrive", "outlevel"]
                },
            )?;
            // Zero drive writes zeros, so the reference may keep shifting
            // the taps even after the Rust response has drained.
            replace(
                name,
                source,
                "if (sqdrive > 0.0){",
                if name == "Crystal" { 2 } else { 1 },
                "{",
            )
        }
        "Huge" => huge(source),
        "Donut" => donut(source),
        "DeNoise" | "DeCrackle" => monitor(name, source),
        "ToTape7" | "ToTape7Mono" => tape(name, source),
        "ToTape8" | "ToTape8Mono" => {
            tape(name, source)?;
            emphasis(name, source)
        }
        "ToTape9" | "ToTape9Mono" => emphasis(name, source),
        "Fracture2" | "Hypersoft" | "Zoom" | "Tube" | "Tube2" => distortion(name, source),
        "ConsoleX3" | "ConsoleX3Mono" | "Dynamics3" | "Dynamics3Mono" => compressor(name, source),
        "DeRez4" => derez(name, source, "Derez"),
        "DeRez5" => derez(name, source, "Bez"),
        _ => Ok(()),
    }
}

fn huge(source: &mut String) -> io::Result<()> {
    let start = unique_offset("Huge", source, "if (slew3L < threshold)")?;
    let end = unique_offset("Huge", source, "double chebyshev =")?;
    if start >= end {
        return Err(source_changed("Huge", "missing harmonic gain ladder"));
    }
    source.replace_range(
        start..end,
        r"
        auto link = [&](double *limits[6], const double *slews) {
            double lift=0.,cut=0.;
            for (int i=5; i>=0; --i) {
                double &v=*limits[i], h=threshold-slews[i];
                v+=copysign(consoleEngagement(fabs(h)*20.)*attack,h);
                if(v>1.) {
                    lift=fmax(lift,consoleEngagement((v-1.)*2.5)); v=1.;
                } else v=v*(1.-lift)+lift;
            }
            for (int i=0;i<6;++i) {
                double &v=*limits[i];
                if(v<0.) {
                    cut=fmax(cut,consoleEngagement(-v*2.5)); v=0.;
                } else v*=1.-cut;
            }
        };
        double *left[]={&limit3L,&limit5L,&limit7L,&limit9L,&limit11L,&limit13L};
        double *right[]={&limit3R,&limit5R,&limit7R,&limit9R,&limit11R,&limit13R};
        double sl[]={slew3L,slew5L,slew7L,slew9L,slew11L,slew13L};
        double sr[]={slew3R,slew5R,slew7R,slew9R,slew11R,slew13R};
        link(left,sl); link(right,sr);
    ",
    );
    Ok(())
}

fn donut(source: &mut String) -> io::Result<()> {
    for side in ['L', 'R'] {
        let curve = format!("bezComp{side}");
        replace(
            "Donut",
            source,
            &format!("{curve}[bez_Ctrl] += (bezMin{side} * bezRez);"),
            1,
            &format!(
                "static double pending{side}=0.;
            const double earlier{side}=pending{side}*bezMin{side};
            {curve}[bez_A]+=earlier{side}*bezRez;
            {curve}[bez_Ctrl]+=(bezMin{side}-earlier{side})*bezRez;
            pending{side}=0.;"
            ),
        )?;
        let marker = format!("{curve}[bez_cycle] -= 1.0;");
        replace(
            "Donut",
            source,
            &marker,
            1,
            &format!("{marker} pending{side}=fmax(0.,1.-{curve}[bez_cycle]/bezRez);"),
        )?;
    }
    Ok(())
}

fn oxide(name: &str, source: &mut String) -> io::Result<()> {
    let classic2 = name == "IronOxideClassic2";
    let flutter = name == "IronOxide5";
    if classic2 {
        replace(
            name,
            source,
            "int cycleEnd = floor(overallscale);",
            1,
            "int cycleEnd = 1;",
        )?;
    }
    let marker = if classic2 {
        "double inputSampleL = *in1;"
    } else {
        "inputSampleL = *in1;"
    };
    // Ramp the normalized speed upstream of the fourth-power tape
    // taper. A linear change in ips can double the first few samples.
    let mut controls = vec!["inputgain", "outputgain"];
    if flutter {
        controls.extend(["depth", "noise", "invdrywet"]);
    }
    smooth(name, source, marker, &controls)?;
    let mut setup = String::from("double fastTaper=1.+ips/15.;\n");
    if !classic2 {
        setup.push_str("double lowspeedscale=5./ips;\n");
    }
    if flutter {
        setup.push_str(
            "double iirAmount=lps/430.;
            double sweeptrim=0.0005*depth/overallscale/overallscale;
            double tempRandy=0.04+0.11/sqrt(ips);
            double dry=1.-fmax(0.,invdrywet);\n",
        );
    } else {
        setup.push_str("double iirAmount=ips/430.;\n");
    }
    source.insert_str(unique_offset(name, source, marker)?, &setup);
    for suffix in ["AL", "AR", "BL", "BR"] {
        let lane = &suffix[1..];
        let bass = format!("iirSample{suffix}");
        let fast = format!("fastIIR{suffix}");
        let hp = format!("{bass} = ({bass} *");
        let record = format!("{fast} = {fast}/fastTaper;");
        // The integrator adds a sample with unity weight. Its equivalent
        // one-pole input is amplified by the reciprocal feedforward term.
        replace(
            name,
            source,
            &hp,
            1,
            &format!(
                "PoleDelay hp{suffix}({bass},inputSample{lane},iirAmount,getSampleRate()); {hp}"
            ),
        )?;
        replace(name,source,&record,1,&format!(
            "double amount{suffix}=1.-1./fastTaper;
             PoleDelay record{suffix}({fast},d{lane}[count]/amount{suffix},amount{suffix},getSampleRate());
             {record}"
        ))?;
    }
    Ok(())
}

fn colors(name: &str, source: &mut String) -> io::Result<()> {
    smooth(
        name,
        source,
        "inputSampleL = *in1;",
        &["gain", "outgain", "wet"],
    )?;
    let index = unique_offset(name, source, "static GainRamp rampgain;")?;
    source.insert_str(
        index,
        "static int lastConsole=-1, priorQuiet=0;
        bool fresh = lastConsole!=console && priorQuiet>=ceil(getSampleRate()*0.001);
        lastConsole=console;
        priorQuiet=(fabs(*in1)<1.e-8 && fabs(*in2)<1.e-8) ? std::min(priorQuiet+1,192) : 0;
    ",
    );
    for gain in ["gain", "outgain", "wet"] {
        let declaration = format!("static GainRamp ramp{gain};");
        replace(
            name,
            source,
            &declaration,
            1,
            &format!("{declaration} if (fresh) ramp{gain}=GainRamp{{}};"),
        )?;
    }
    // Process both window lengths on the original mirrored input.
    // The second evaluation stores the same current sample, and neither
    // branch advances gcount until both detector values are available.
    let a = unique_offset(name, source, "const bool resized = offsetA")?;
    let b = unique_offset(name, source, "gcount--;")?;
    let envelope = source
        .get(a..b)
        .ok_or_else(|| source_changed(name, "sag window"))?;
    source.replace_range(
        a..b,
        &format!(
            r"
        static SettingFade color;
        if(fresh) color=SettingFade{{}};
        color.follow(console,getSampleRate());
        static int secondWindow=0;
        static double nextL=0.,nextR=0.;
        if (color.start) {{
            nextL=controlL; nextR=controlR; secondWindow=previousWindow;
        }} else if(color.promote) {{
            controlL=nextL; controlR=nextR; previousWindow=secondWindow;
        }}
        auto update=[&](int model,double&controlL,double&controlR,int&previousWindow){{
            constexpr int window[]={{0,4,3,5,8,5,7,7,6}};
            const int offsetA=window[model];
            double applyconvL,applyconvR;
            {envelope}
            return std::array<double,2>{{applyconvL,applyconvR}};
        }};
        auto current=update(color.a,controlL,controlR,previousWindow);
        const double blend=color.mix*color.mix*(3.-2.*color.mix);
        auto incoming=current;
        if (color.a!=color.b) incoming=update(color.b,nextL,nextR,secondWindow);
    "
        ),
    );
    super::blocks(name, source, "switch (console)\n\t\t{", 2, |index, body| {
        let gain = if index == 0 {
            "applyconvL"
        } else {
            "applyconvR"
        };
        let x = if index == 0 {
            "inputSampleL"
        } else {
            "inputSampleR"
        };
        Ok(format!(
            "{{ auto response = [&](int console,double {x},double {gain}) {{
                switch (console) {{ {body} }}
                return {x};
            }};
            double first=response(color.a,{x},current[{index}]);
            {x} = color.a==color.b ? first : first*(1.-blend)+response(color.b,{x},incoming[{index}])*blend;
        }}"
        ))
    })
}

fn sample_delay(name: &str, source: &mut String) -> io::Result<()> {
    let mono = name == "SampleUndelay";
    let (rate, state) = if mono {
        ("GetSampleRate()", "")
    } else {
        replace(name, source, "(4410.0*overallscale)", 1, "4410.0")?;
        replace(
            name,
            source,
            "if (offset > 16380) offset = 16380;",
            1,
            "if (offset>4510) offset=4510;",
        )?;
        replace(
            name,
            source,
            "int maxtime = 16384;",
            1,
            "int maxtime = 19642;",
        )?;
        (
            "getSampleRate()",
            "static SettingFade taps; static GainRamp fractionChange,phaseChange;",
        )
    };
    let start = unique_offset(name, source, "count += offset;")?;
    let end = unique_offset(name, source, "gcount--;")?;
    let original = source
        .get(start..end)
        .ok_or_else(|| source_changed(name, "reordered delay taps"))?;
    let grid = if mono {
        "(exact ? 20.*center : GetSampleRate())"
    } else {
        rate
    };
    let age = if mono {
        "exact ? at*scale : hostDelay+(at-2205)*scale"
    } else {
        "at*scale"
    };
    let lanes: &[&str] = if mono { &[""] } else { &["L", "R"] };
    let mut read = String::new();
    for ch in lanes {
        super::check_occurrences(
            name,
            original,
            &format!("inputSample{ch} = p{ch}[count-"),
            1,
        )?;
        super::check_occurrences(
            name,
            original,
            &format!("inputSample{ch} += p{ch}[count+1-"),
            1,
        )?;
        writeln!(read,"inputSample{ch}=sampleAt(p{ch},offset)*(1.-subsample)+sampleAt(p{ch},offset+1)*subsample;").expect("write to string");
    }
    let mut loop_body = format!(
        "{state}
        const double wantedPhase=phase, wantedFraction=subsample;
        double phase=phaseChange.follow(wantedPhase,int({rate}*0.002));
        double dryLevel=1.-fabs(phase);
        double subsample=fractionChange.follow(wantedFraction,int({rate}*0.002));
        taps.follow(offset,{rate});
        auto sampleAt = [&](double *p, int at) {{
            const double scale=(1./44100.)*{grid};
            auto x=[&](int i){{return p[(gcount+i)%(maxtime+1)];}};
            return TimedHistory::precise({age},scale,x);
        }};
        auto readTap = [&](int offset) {{ {read} }};
        readTap(taps.a);
        if (taps.a!=taps.b) {{"
    );
    for ch in lanes {
        writeln!(loop_body, "double first{ch}=inputSample{ch};").expect("write to string");
    }
    loop_body.push_str("readTap(taps.b);");
    for ch in lanes {
        writeln!(
            loop_body,
            "inputSample{ch} = first{ch}*(1.-taps.mix)+inputSample{ch}*taps.mix;"
        )
        .expect("write to string");
    }
    loop_body.push('}');
    source.replace_range(start..end, &loop_body);
    Ok(())
}

fn derez(name: &str, source: &mut String, suffix: &str) -> io::Result<()> {
    let bright = format!("bright{suffix}");
    let bass = format!("bassis{suffix}");
    let trim = format!("if ({bright} > 1.0)");
    replace(
        name,
        source,
        &trim,
        1,
        &format!("int requestedPeriod = {bright} > 1. ? int({bright}) : 0;\n{trim}"),
    )?;
    let sample = "double inputSampleL = *in1;";
    replace(
        name,
        source,
        sample,
        1,
        &format!(
            "{sample}
         static double brightBank[2][bez_total][2] = {{}};
         static SettingFade selectBright;
         selectBright.follow(requestedPeriod,overallscale * 44100.);
         if (selectBright.start) memcpy(brightBank[1],brightBank[0],sizeof brightBank[0]);
         if (selectBright.promote) memcpy(brightBank[0],brightBank[1],sizeof brightBank[0]);"
        ),
    )?;
    // The originals have separate storage per pass. Keep their filter
    // calculations inside the loop and advance each active period once.
    replace(
        name,
        source,
        &format!("if ({bright} < 1.0)"),
        2,
        &format!(
            "{{
          double dryL = inputSampleL, dryR = inputSampleR, oneL = 0., oneR = 0.;
          for (int k = 0; k <= int(selectBright.a != selectBright.b); k++) {{
            auto &bezEQ = brightBank[k];
            int period = k ? selectBright.b : selectBright.a;
            double span = fmax(1.,period);
            double {bright} = 0.99999999/span;
            double brightTrim = 1.-{bright}*(span/(span+1.));
            inputSampleL = dryL; inputSampleR = dryR;"
        ),
    )?;
    replace(
        name,
        source,
        "inputSampleR /= brightTrim;",
        2,
        "inputSampleR /= brightTrim;
         }
         if (!period) {inputSampleL = dryL; inputSampleR = dryR;}
         if (!k) {oneL = inputSampleL; oneR = inputSampleR;}
         else {
           inputSampleL = oneL + (inputSampleL-oneL)*selectBright.mix;
           inputSampleR = oneR + (inputSampleR-oneR)*selectBright.mix;
         }
        }",
    )?;
    let activate = format!("if ({bass} > 0.0) {{");
    replace(
        name,
        source,
        &activate,
        2,
        &format!(
            "{{ static double bassL = 0., bassR = 0.;
         double previousL = inputSampleL, previousR = inputSampleR;
         {activate}"
        ),
    )?;
    replace(
        name,
        source,
        "inputSampleR /= bassisTrim;",
        2,
        "inputSampleR /= bassisTrim;
         bassL = inputSampleL-previousL; bassR = inputSampleR-previousR;
         }
         if (mixBass < 1.) {
             inputSampleL = previousL + bassL*mixBass;
             inputSampleR = previousR + bassR*mixBass;
         }",
    )?;
    if name == "DeRez4" {
        let marker = "if (Sderez < 1.0) {";
        replace(
            name,
            source,
            marker,
            1,
            "static double heldL = 0., heldR = 0.;
             if (Sderez < 1.0) {",
        )?;
        replace(
            name,
            source,
            "inputSampleR /= Strim;",
            1,
            "inputSampleR /= Strim;
             heldL = inputSampleL; heldR = inputSampleR;
             inputSampleL *= open; inputSampleR *= open;",
        )?;
        for ch in ['L', 'R'] {
            replace(
                name,
                source,
                &format!("inputSample{ch} = 0.0;"),
                1,
                &format!("inputSample{ch} = held{ch}*open;"),
            )?;
        }
    }
    super::reducer::apply(name, source, suffix)
}

// Continue applying release but do not feed the detector new peaks in
// bypass. Keep using the original compressor curve until the fade ends.
fn compressor(name: &str, source: &mut String) -> io::Result<()> {
    let mono = name.ends_with("Mono");
    let console = name.starts_with("Console");
    let start = unique_offset(name, source, "bezComp[bez_min] = fmax(")?;
    let last = "bezComp[bez_comp] = ((1.0-(fmin(bezComp[bez_comp],0.9999))));";
    let end = unique_offset(name, source, last)? + last.len();
    let update = source
        .get(start..end)
        .ok_or_else(|| source_changed(name, "detector stages out of order"))?;
    check_occurrences(name, update, ",ctrl);", 1)?;
    let loop_body = format!(
        "if (!compBypass || bezComp[bez_cycle] != 0.0 || bezComp[bez_A] != 0.0 || bezComp[bez_B] != 0.0 || bezComp[bez_C] != 0.0) {{
             if (compBypass) ctrl = 0.;
             {update}
        }}"
    );
    source.replace_range(start..end, &loop_body);
    let marker = if console {
        "if (!compBypass && bezThresh > 0.0) {"
    } else {
        "if (!compBypass) {"
    };
    let lanes = if mono { "L" } else { "LR" };
    let mut blend = String::new();
    for ch in lanes.chars() {
        writeln!(blend,
            "if (compMix < 1.) inputSample{ch} = dryComp{ch} + (inputSample{ch}-dryComp{ch})*compMix;"
        ).expect("writing to a string cannot fail");
    }
    replace(
        name,
        source,
        marker,
        1,
        "static BypassFade compressorSwitch;
         double compMix = compressorSwitch.follow(!compBypass,overallscale*44100.);
         if (bezThresh > 0.) {",
    )?;
    let end = if mono {
        "//end Dynamics3\n\t\t}"
    } else {
        "} //end Dynamics3"
    };
    replace(name, source, end, 1, &format!("{blend}\n{end}"))?;
    if console {
        let mut before = String::from(
            "static BypassFade tapeSwitch;
             double tapeMix = tapeSwitch.follow(!tapeBypass,overallscale*44100.);
             if (tapeMix > 0.) {",
        );
        let mut mix = String::new();
        let mut clear = String::new();
        for (ch, lane) in lanes.chars().zip(['A', 'B']) {
            write!(before, " double before{ch} = inputSample{ch};")
                .expect("writing to a string cannot fail");
            write!(mix," if (tapeMix < 1.) inputSample{ch} = before{ch} + (inputSample{ch}-before{ch})*tapeMix;").expect("writing to a string cannot fail");
            for slot in ['A', 'B', 'C', 'D'] {
                write!(clear, " bip[bip_pv{lane}{slot}] = 0.;")
                    .expect("writing to a string cannot fail");
            }
        }
        replace(name, source, "if (!tapeBypass) {", 1, &before)?;
        replace(
            name,
            source,
            "} //end Weave",
            1,
            &format!("{mix} }} else {{ {clear} }} //end Weave"),
        )?;
    }
    if mono {
        // The AU kernel instance owns the fade. A static here would
        // advance twice per frame and couple the two mono channels.
        replace(name, source, "static BypassFade compressorSwitch;", 1, "")?;
        if console {
            replace(name, source, "static BypassFade tapeSwitch;", 1, "")?;
        }
    }
    Ok(())
}

/// Shadow the block's targets with independent per-sample coefficients.
/// Declare these in the sample loop before the first use of a coefficient.
pub(super) fn smooth(
    name: &str,
    source: &mut String,
    marker: &str,
    targets: &[&str],
) -> io::Result<()> {
    let mut setup = String::new();
    let ramp = if matches!(
        name,
        "BitShiftPan"
            | "BitDualPan"
            | "Inflamer"
            | "Console0Channel"
            | "Console0Buss"
            | "ConsoleLAChannel"
            | "ConsoleMCChannel"
            | "ConsoleMDChannel"
            | "EveryTrim"
            | "HermeTrim"
            | "BussColors4"
            | "IronOxideClassic"
            | "IronOxideClassic2"
            | "IronOxide5"
    ) {
        "GainRamp"
    } else {
        "ControlRamp"
    };
    let preamp = matches!(
        name,
        "Apicolypse"
            | "Calibre"
            | "Elation"
            | "Cider"
            | "Crystal"
            | "Luxor"
            | "Neverland"
            | "Precious"
    );
    for x in targets {
        let trim = (preamp && *x != "sqdrive") || name == "BussColors4";
        let ramp = if trim { "GainRamp" } else { ramp };
        let follow = if trim { "level" } else { "follow" };
        writeln!(
            setup,
            "static {ramp} ramp{x};
             const double target{x} = {x};
             double {x} = ramp{x}.{follow}(target{x},int(getSampleRate()*0.002));"
        )
        .expect("write to string");
    }
    setup.push_str(marker);
    replace(name, source, marker, 1, &setup)
}

fn distortion(name: &str, source: &mut String) -> io::Result<()> {
    let frame = "double inputSampleL = *in1;";
    let dither = if source.contains("//begin 32 bit stereo floating point dither") {
        "//begin 32 bit stereo floating point dither"
    } else {
        "//begin 64 bit stereo floating point dither"
    };
    let (start, end, request, setup) = match name {
        "Fracture2" => (
            "inputSampleL *= density;",
            "if (wet !=1.0)",
            "stages",
            "int stages = order;",
        ),
        "Zoom" => {
            replace(
                name,
                source,
                "for (int count = 0; count < sqrt(zoomStages); count++) zoom *= fabs(zoom);",
                1,
                "",
            )?;
            replace(
                name,
                source,
                frame,
                1,
                &format!(
                    "static GainRamp amount;
                     const double targetZoom = zoom;
                     double zoom = amount.level(targetZoom, int(getSampleRate()*0.004));
                     {frame}"
                ),
            )?;
            (
                "for (int count = 0; count < zoomStages; count++) {",
                dither,
                "ceilingDepth(zoomStages)",
                "double zoomStages = order, amount = zoom;
              double zoom = amount;
              for (int i=0; i<sqrt(zoomStages); ++i) zoom *= fabs(zoom);",
            )
        }
        "Hypersoft" => {
            replace(
                name,
                source,
                "int stages = (int)(B*12.0)+2;",
                1,
                "double stages = floorDepth(B*12.+2.);",
            )?;
            replace(
                name,
                source,
                " += ((sin(inputSample",
                2,
                " += fmin(1.,stages-count)*((sin(inputSample",
            )?;
            (
                "inputSampleL *= inputGain;",
                "inputSampleL *= outputGain;",
                "stages",
                "double stages = order;
              auto prior = [&](int c) {
                TimedHistory recent;
                for (int i=5; i>=0; --i) recent.data.push_back(state[2*i+c]);
                return recent.read((1./44100.)*getSampleRate()-1.);
              };
              double oldL=prior(0), oldR=prior(1);
              for (int i=11; i>=2; --i) state[i]=state[i-2];
              state[0]=oldL; state[1]=oldR;
              double& lastSampleL = state[0];
              double& lastSampleR = state[1];",
            )
        }
        _ => {
            let first = if name == "Tube" {
                smooth(name, source, frame, &["gain"])?;
                "inputSampleL *= gain;"
            } else {
                smooth(name, source, frame, &["inputPad"])?;
                "if (inputSampleL > 1.0) inputSampleL = 1.0;"
            };
            (first,dither,"powerfactor",
             "int powerfactor = order;
              double asymPad = powerfactor, gainscaling = 1./(powerfactor+1), outputscaling = 1.+1./powerfactor;
              double& previousSampleC = state[0];
              double& previousSampleD = state[1];
              double& previousSampleE = state[2];
              double& previousSampleF = state[3];")
        }
    };
    let begin = unique_offset(name, source, start)?;
    let end = unique_offset(name, source, end)?;
    let original = source
        .get(begin..end)
        .ok_or_else(|| source_changed(name, "reordered transfer function"))?;
    if name == "Fracture2" {
        source.replace_range(
            begin..end,
            &format!(
                "static SettingFade orderFade;
             static SettingBlend<double> drive;
             orderFade.follow({request},getSampleRate());
             drive.follow(density,getSampleRate());
             double left=inputSampleL,right=inputSampleR;
             auto shape=[&](int order) {{
                {setup}
                auto wave=[&](double density) {{
                    double inputSampleL=left,inputSampleR=right;
                    {original}
                    return std::array<double,2>{{{{inputSampleL,inputSampleR}}}};
                }};
                auto a=wave(drive.a), b=wave(drive.b);
                double mix=drive.mix*drive.mix*(3.-2.*drive.mix);
                for(int j=0;j<2;++j) a[j]=a[j]*(1.-mix)+b[j]*mix;
                return a;
             }};
             auto first=shape(orderFade.a),second=shape(orderFade.b);
             inputSampleL=first[0]*(1.-orderFade.mix)+second[0]*orderFade.mix;
             inputSampleR=first[1]*(1.-orderFade.mix)+second[1]*orderFade.mix;\n"
            ),
        );
        return Ok(());
    }
    if name == "Zoom" {
        let mixed = format!(
            "static StageFade<5> taps;
             taps.select({request},getSampleRate());
             double left = inputSampleL, right = inputSampleR;
             double sumL=0.,sumR=0.;
             for (int order=1;order<=taps.end;++order) {{
                 double weight=taps.tap(order);
                 if(weight==0.) continue;
                 double inputSampleL = left, inputSampleR = right;
                 {setup}
                 {original}
                 sumL += inputSampleL*weight;
                 sumR += inputSampleR*weight;
             }}
             inputSampleL=sumL; inputSampleR=sumR;\n"
        );
        source.replace_range(begin..end, &mixed);
        return Ok(());
    }
    let (history_size, number) = if name == "Hypersoft" {
        (12, "double")
    } else {
        (4, "int")
    };
    let mixed = format!(
        "static SettingBlend<{number}> orderFade;
         static std::array<double,{history_size}> histories[2] = {{}};
         orderFade.follow({request},getSampleRate());
         if (orderFade.start) histories[1] = histories[0];
         if (orderFade.promote) histories[0] = histories[1];
         const double left = inputSampleL, right = inputSampleR;
         auto shape = [&]({number} order,std::array<double,{history_size}>& state) {{
             double inputSampleL = left, inputSampleR = right;
             {setup}
             {original}
             return std::array<double,2>{{{{inputSampleL,inputSampleR}}}};
         }};
         auto first = shape(orderFade.a,histories[0]);
         if (orderFade.a != orderFade.b) {{
             auto second = shape(orderFade.b,histories[1]);
             for (int ch=0; ch<2; ++ch) first[ch] = second[ch]*orderFade.mix + first[ch]*(1.-orderFade.mix);
         }}
         inputSampleL = first[0];
         inputSampleR = first[1];\n"
    );
    source.replace_range(begin..end, &mixed);
    Ok(())
}

fn monitor(name: &str, source: &mut String) -> io::Result<()> {
    let start = "double inputSampleL = *in1;";
    let target = if name == "DeCrackle" {
        "audition + (1.-audition)*wet"
    } else {
        "wet"
    };
    replace(
        name,
        source,
        start,
        1,
        &format!(
            "static BypassFade listen;
         static ControlRamp blend;
         double audition=1.-consoleEngagement(wet);
         double monitor = listen.follow(audition, getSampleRate());
         double target = {target};
         double wet = blend.follow(target,int(getSampleRate()*0.002));
         {start}"
        ),
    )?;
    // The DeCrackle delay correction already separates the monitor
    // from the normal Surface path.
    if name == "DeNoise" {
        replace(
            name,
            source,
            "if (wet == 0.0) {\n\t\t\tdrySampleL = inputSampleL - drySampleL;\n\t\t\tdrySampleR = inputSampleR - drySampleR;\n\t\t}",
            1,
            "",
        )?;
        for ch in ['L', 'R'] {
            let (x, dry) = (format!("inputSample{ch}"), format!("drySample{ch}"));
            let mix = format!("({x}*wet) + ({dry}*(1.0-wet))");
            replace(
                name,
                source,
                &mix,
                1,
                &format!("({mix})*(1.-monitor) + ({x}-{dry})*monitor"),
            )?;
        }
    }
    Ok(())
}

fn emphasis(name: &str, source: &mut String) -> io::Result<()> {
    // The decks run on their original clock. Release only the signal
    // memory as Shape closes. The gain must retain its last reading.
    let channels = if name.ends_with("Mono") { "L" } else { "LR" };
    for ch in channels.chars() {
        for phase in ["Enc", "Dec"] {
            let cell = format!("iir{phase}{ch}");
            let freq = format!("iir{phase}Freq");
            let update =
                format!("{cell} = ({cell} * (1.0 - {freq})) + (inputSample{ch} * {freq});");
            let timed =
                format!("{{ PoleDelay signal({cell},inputSample{ch},{freq},44100.);{update} }}");
            replace(name, source, &update, 1, &timed)?;
        }
    }
    Ok(())
}

fn tape(name: &str, source: &mut String) -> io::Result<()> {
    let channels = if name.ends_with("Mono") { "L" } else { "LR" };
    for ch in channels.chars() {
        let x = format!("LowsSample{ch}");
        let state = format!("iirLowCutoff{ch}");
        let update = format!("{state} = ({state} * (1.0-iirSubFreq)) + ({x}*iirSubFreq);");
        let cut = format!("{x} -= {state};");
        let begin = unique_offset(name, source, &update)?;
        let end = unique_offset(name, source, &cut)?;
        let guard = "if (iirSubFreq > 0.0) {";
        let start = source[..begin]
            .rfind(guard)
            .ok_or_else(|| source_changed(name, guard))?;
        let tail = &source[end + cut.len()..];
        let close = tail
            .find('}')
            .ok_or_else(|| source_changed(name, "unclosed sub filter"))?;
        let new = format!(
            "{{ bool live = 1.-iirSubFreq != 1.;
              double amount = live ? iirSubFreq : 0.;
              if (amount < 2e-5) {{
                  double t = 1.-amount/2e-5;
                  {state} = fabs({state}) < 1e-30 ? 0. : {state}*(1.-t*t/128.);
              }}
              if (live) {{ {update} }}
              if (fabs({state})<1.18e-23) {state}=0.;
              {x} -= {state};
            }}"
        );
        source.replace_range(start..=end + cut.len() + close, &new);
    }
    Ok(())
}
