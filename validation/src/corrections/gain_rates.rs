//! Physical gain trajectories and the level-dependent history behind them.
use super::{dynamics_rates, replace};
use std::io;

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "PurestGain" | "PurestFade" | "Console4Channel" | "Console4Buss"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    if !applies(name) {
        return Ok(());
    }
    dynamics_rates::chase(name, source, 44100)?;
    match name {
        "Console4Buss" => {
            for channel in ['L', 'R'] {
                let old = format!(
                    "slewcompensation = fabs(inputSample{channel} - lastSample{channel}) * overallscale;"
                );
                let next = format!("static TimedHistory previous{channel};
                    slewcompensation = fabs(inputSample{channel} - previous{channel}.push(inputSample{channel},overallscale));");
                replace(name, source, &old, 1, &next)?;
            }
            Ok(())
        }
        "PurestGain" | "PurestFade" => {
            let original = if name == "PurestGain" {
                "gainBchase = (((gainBchase*4000)+targetBgain)/4001);"
            } else {
                replace(
                    name,
                    source,
                    "((getSampleRate()*0.004) / fadeSpeed)",
                    1,
                    "((44100.*0.004) / fadeSpeed)",
                )?;
                "gainBchase = (((gainBchase*fadeSpeed)+targetBgain)/(fadeSpeed+1.0));"
            };
            let speed = if name == "PurestGain" {
                "4000."
            } else {
                "fadeSpeed"
            };
            replace(
                name,
                source,
                original,
                1,
                &format!(
                    "if(getSampleRate()==44100.){{{original}}} else {{
                const double cycles=44100./getSampleRate();
                gainBchase+=(targetBgain-gainBchase)*-expm1(-log1p(1./{speed})*cycles);
            }}"
                ),
            )
        }
        _ => Ok(()),
    }
}
