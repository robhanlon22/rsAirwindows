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
                        &format!("fmax({slow}, (1.0-{gain})*(10.0/getSampleRate()))"),
                    )?;
                }
            }
        }
        "Podcast" => {
            for stage in 1..=5 {
                for (ch, input) in [('L', 1), ('R', 2)] {
                    let gain = format!("c{stage}{ch}");
                    let chain = (1..=stage)
                        .map(|i| format!("c{i}{ch}"))
                        .collect::<Vec<_>>()
                        .join("*");
                    let delta = format!("trigger/speed{}", 6 - stage);
                    let marker = format!("{gain} += {delta};");
                    replace(
                        name,
                        source,
                        &marker,
                        1,
                        &format!(
                            r"{gain} = {gain} + {delta} <= 0. ? {gain}*0.5 : {gain} + {delta};
                            {{
                                static double recovery=0.;
                                if (fabs(*in{input})>=1e-6) {{
                                    double t=std::clamp((.25-std::max({gain},2.*({chain})))*8.,0.,1.);
                                    recovery=t*t*(3.-2.*t);
                                }} else if ({gain}<1.) {{
                                    {gain} += (1.-{gain}) * (5. / getSampleRate()) * recovery;
                                }}
                            }}"
                        ),
                    )?;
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
