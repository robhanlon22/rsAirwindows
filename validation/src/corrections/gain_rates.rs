//! Physical gain trajectories and the level-dependent history behind them.
use super::{check_occurrences, dynamics_rates, replace, source_changed};
use std::io;

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "PurestGain"
            | "PurestFade"
            | "Console4Channel"
            | "Console4Buss"
            | "PurestConsole4"
            | "PurestConsole4Mono"
            | "PurestConsole4Buss"
            | "PurestConsole4Channel"
            | "PurestWarm3"
            | "Spiral3"
            | "Weave"
            | "TapeHack3"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    if !applies(name) {
        return Ok(());
    }
    match name {
        "PurestGain" | "PurestFade" | "Console4Buss" | "Console4Channel" => {
            dynamics_rates::chase(name, source, 44100)?;
        }
        "PurestWarm3" => return compensation(name, source),
        "PurestConsole4Buss" | "PurestConsole4Channel" => return smoothing(name, source),
        _ => {
            smoothing(name, source)?;
            return compensation(name, source);
        }
    }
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

// The period is quantized at the original control rate. Do not
// discard the remainder when a host grid crosses the next period.
fn smoothing(name: &str, source: &mut String) -> io::Result<()> {
    replace(name, source, "/overallscale,0.00001)", 1, ",0.00001)")?;
    replace(
        name,
        source,
        "bezierRez = 0.99999999/stepped;",
        1,
        "bezierRez = (0.99999999/stepped)/overallscale;",
    )?;
    replace(
        name,
        source,
        "bezier[bezier_cycle] > bezierTrim",
        1,
        "bezier[bezier_cycle] >= 0.99999999-1.e-11",
    )?;
    replace(name, source, "controlsReady ? 0.0 : bezierRez;", 1, "controlsReady ?
        (bezier[bezier_cycle]>0.99999999+1.e-11 ? bezier[bezier_cycle]-0.99999999 : 0.) : bezierRez;")
}

fn compensation(name: &str, source: &mut String) -> io::Result<()> {
    let mono = name == "PurestConsole4Mono";
    let switched = mono || name == "PurestConsole4";
    let scale = if mono {
        "GetSampleRate()/44100."
    } else {
        "getSampleRate()/44100."
    };
    if name == "PurestWarm3" {
        replace(
            name,
            source,
            "if (asym != 0.0) {",
            1,
            "if (asym == 0.) { lossL.skip(); lossR.skip(); } else {",
        )?;
    }
    for ch in if mono { &["L"][..] } else { &["L", "R"][..] } {
        let lane = if mono { "" } else { ch };
        let dry = if switched {
            format!("dry{ch}")
        } else {
            "bip_delta".to_owned()
        };
        let begin = format!("bip[bip_dv{lane}A] = {dry} - inputSample{ch};");
        let end = format!(
            "inputSample{ch} *= (1.0+(fabs(bip[bip_dv{lane}C])*0.0618)+(fabs(bip[bip_dv{lane}D])*-0.05982)+(fabs(bip_dvE)*0.0206));"
        );
        let count = if switched { 2 } else { 1 };
        check_occurrences(name, source, &begin, count)?;
        check_occurrences(name, source, &end, count)?;
        for _ in 0..count {
            let start = source
                .find(&begin)
                .ok_or_else(|| source_changed(name, &begin))?;
            let tail = source
                .find(&end)
                .filter(|pos| *pos > start)
                .ok_or_else(|| source_changed(name, &end))?;
            source.replace_range(
                start..tail + end.len(),
                &format!("inputSample{ch}=loss{ch}.apply({dry},inputSample{ch},{scale});"),
            );
        }
    }
    Ok(())
}
