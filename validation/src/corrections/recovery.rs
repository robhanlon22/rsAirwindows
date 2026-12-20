//! Release and history corrections for the temporary C++ renders.
use super::replace;
use std::{fmt::Write as _, io};

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "Elation"
            | "Podcast"
            | "Swell"
            | "Console8BussHype"
            | "Console8BussIn"
            | "Console8ChannelHype"
            | "Console8ChannelIn"
            | "Console8SubHype"
            | "Console8SubIn"
            | "CrunchCoat"
            | "kRockstar"
            | "kRockstar2"
            | "kCyberCity"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    if !applies(name) {
        return Ok(());
    }
    match name {
        "Elation" => {
            for stage in "ABCD".chars() {
                for ch in ['L', 'R'] {
                    let gain = format!("comp{stage}{ch}");
                    let slow = format!("pow((1.0-{gain})*recoveryspd,7)");
                    replace(
                        name,
                        source,
                        &slow,
                        1,
                        &format!("fmax(({slow})/designScale, (1.0-{gain})*(10.0/getSampleRate()))"),
                    )?;
                }
            }
        }
        "Podcast" => {
            for stage in 1..=5 {
                for (ch, input) in [('L', 1), ('R', 2)] {
                    let gain = format!("c{stage}{ch}");
                    let delta = format!("trigger/speed{}", 6 - stage);
                    let marker = format!("{gain} += {delta};");
                    replace(name,source,&marker,1,&format!(
                        "{gain} = {gain} + {delta} <= 0. ? {gain}*0.5 : {gain} + {delta};
                         if (fabs(*in{input}) < 1e-6 && {gain} < 1.) {gain} += (1. - {gain}) * (5. / getSampleRate());"
                    ))?;
                }
            }
        }
        "Swell" => {
            for ch in ['L', 'R'] {
                let marker = format!("swell{ch} *= (1.0 - speedOff);");
                replace(
                    name,
                    source,
                    &marker,
                    1,
                    &format!("{{ {marker} if(swell{ch} < 1.18e-23) swell{ch} = 0.; }}"),
                )?;
            }
        }
        "kRockstar" | "kRockstar2" | "kCyberCity" => {
            replace(name,source,"double drySampleR = inputSampleR;",1,
                "double drySampleR = inputSampleR;
                 double peak = fmax(fabs(inputSampleL),fabs(inputSampleR));
                 roomLevel = fmax(roomLevel * (1. - 8. / getSampleRate()), peak < 1.e-6 ? 0. : fmin(1., peak*8.));
                 if (roomLevel < 1.18e-23) roomLevel = 0.;")?;
            if name == "kRockstar2" {
                replace(
                    name,
                    source,
                    " += roomNoiseL;",
                    2,
                    " += roomNoiseL*roomLevel;",
                )?;
            } else {
                replace(name, source, "+roomNoiseL)", 2, "+roomNoiseL*roomLevel)")?;
            }
        }
        "CrunchCoat" => coat(source)?,
        _ => {
            for (ch, input) in [('L', 1), ('R', 2)] {
                replace(
                    name,
                    source,
                    &format!("double inputSample{ch} = *in{input};"),
                    1,
                    &format!("double inputSample{ch} = fmin(32.,fmax(-32., *in{input}));"),
                )?;
            }
        }
    }
    Ok(())
}

fn coat(source: &mut String) -> io::Result<()> {
    // The test host can clear its lines directly. The real-time implementation
    // invalidates reads using an age counter and preserves the allocated tank.
    let mut clear = String::new();
    for line in 'A'..='P' {
        for ch in ['L', 'R'] {
            let lane = format!("a{line}{ch}");
            writeln!(clear, "memset({lane},0,sizeof({lane})); count{line}{ch}=1;")
                .expect("string append");
        }
    }
    let clock = "cycle = std::max(0.,std::min(2.,cycle + (derez+lastVerb)));";
    replace("CrunchCoat",source,clock,1,&format!("
        bool running = derez*getSampleRate() >= 1.;
        if (roomFade < 0.) roomFade = running ? 1. : 0.;
        roomFade = running ? fmin(1.,roomFade+500./getSampleRate()) : fmax(0.,roomFade-500./getSampleRate());
        if (running) idleFrames = std::max(0, idleFrames - 1);
        else if (idleFrames < 2048 && ++idleFrames == 2048) {{
           {clear}
           feedbackAL=feedbackBL=feedbackCL=feedbackDL=0.;
           feedbackDR=feedbackHR=feedbackLR=feedbackPR=0.;
           lastTwoL=lastTwoR=lastRefL=lastRefR=lastStepL=lastStepR=0.;
           cycle=1.; lastVerb=0.001;
        }}
        if (idleFrames < 2048) {{
        {clock}"))?;
    replace(
        "CrunchCoat",
        source,
        "if (derez == 0.0) {",
        1,
        "inputSampleL *= roomFade; inputSampleR *= roomFade; } else {",
    )
}
