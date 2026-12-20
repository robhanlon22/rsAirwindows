//! Standalone bass processors and the equivalent monitoring modes.
use super::{replace, unique_offset};
use std::io;

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "Floor"
            | "RetroBass"
            | "SubsOnly"
            | "Ditherbox"
            | "Monitoring"
            | "Monitoring2"
            | "Monitoring3"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    let subs =
        "(overallscale==1.?2250./44100.:-std::expm1(std::log1p(-2250./44100.)/overallscale))";
    match name {
        "SubsOnly" | "Ditherbox" => replace(
            name,
            source,
            "iirAmount /= overallscale;",
            1,
            &format!("iirAmount={subs};"),
        ),
        "Monitoring" | "Monitoring2" | "Monitoring3" => {
            replace(name, source, "(2250/44100.0) / overallscale", 1, subs)
        }
        "Floor" => {
            replace(
                name,
                source,
                "(setting/4.0)/overallscale",
                1,
                "(setting/4.0)",
            )?;
            for ch in ['L', 'R'] {
                for stage in 'A'..='E' {
                    let state = format!("iirSample1{stage}{ch}");
                    let marker = format!("{state} = ({state} *");
                    replace(
                        name,
                        source,
                        &marker,
                        1,
                        &format!(
                            "PoleDelay pole{stage}{ch}({state},inputSample{ch},offset*iirAmount,getSampleRate());{marker}"
                        ),
                    )?;
                }
            }
            Ok(())
        }
        "RetroBass" => {
            replace(
                name,
                source,
                "pow(A*0.5,2.0)/overallscale",
                1,
                "pow(A*0.5,2.0)",
            )?;
            for ch in ['L', 'R'] {
                let marker = format!("rbSample{ch} = (rbSample{ch} *");
                replace(
                    name,
                    source,
                    &marker,
                    1,
                    &format!(
                        "static TimedCompensation bias{ch};PoleDelay pole{ch}(rbSample{ch},inputSample{ch},rbAmount,getSampleRate()); {marker}"
                    ),
                )?;
                let start = unique_offset(
                    name,
                    source,
                    &format!("bip[bip_drb{ch}A] = bip_delta - inputSample{ch};"),
                )?;
                let last = "(fabs(bip_drbE)*0.0206));";
                let end = start
                    + source[start..]
                        .find(last)
                        .ok_or_else(|| super::source_changed(name, last))?
                    + last.len();
                source.replace_range(
                    start..end,
                    &format!(
                        "inputSample{ch}=bias{ch}.apply(bip_delta,inputSample{ch},overallscale);"
                    ),
                );
            }
            Ok(())
        }
        _ => Ok(()),
    }
}
