//! Hold the cutoff and depth at their original 44.1 kHz values. Wrap
//! the upstream state updates in a pair of rate-adjusted delays.
use super::{
    cuts::{self, Filter},
    replace, source_changed, unique_offset,
};
use std::io;

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    let mut paths = Vec::new();
    match cuts::filter(name) {
        Some(Filter::Fixed | Filter::Variable) => {
            replace(name, source, "0.002),overallscale)", 1, "0.002),1.0)")?;
            replace(
                name,
                source,
                ",overallscale+2.0); //the highpass",
                1,
                ",3.0); //the highpass",
            )?;
            if name.starts_with("ConsoleX3") {
                paths.extend([
                    ("H", "lowSample", "bezier[bezierHFreq]"),
                    ("L", "inputSample", "bezier[bezierLFreq]"),
                ]);
            } else {
                paths.extend([("H", "lowSample", "hFreq"), ("L", "inputSample", "lFreq")]);
            }
        }
        Some(Filter::Angle) => {
            replace(name, source, "pow(A,overallscale+2.0)", 1, "pow(A,3.0)")?;
            paths.push(("", "inputSample", "FT"));
        }
        Some(Filter::Guitar) => {
            replace(name, source, "pow(G,overallscale)", 1, "double(G)")?;
            replace(name, source, "pow(H,overallscale+3.0)", 1, "pow(H,4.0)")?;
            paths.extend([("B", "lowSample", "lFreq"), ("H", "inputSample", "hFreq")]);
        }
        _ if name == "AngleEQ" => {
            for (param, power) in [('D', 1), ('E', 1), ('F', 4), ('G', 4)] {
                let exponent = if power == 1 {
                    "overallscale"
                } else {
                    "overallscale+3.0"
                };
                replace(
                    name,
                    source,
                    &format!("pow({param},{exponent})"),
                    1,
                    &format!("pow({param},{power}.)"),
                )?;
            }
            paths.extend([
                ("H", "inputSample", "hFreq"),
                ("MH", "inputSample", "mlFreq"),
                ("ML", "midSample", "mhFreq"),
                ("L", "lowSample", "lFreq"),
            ]);
        }
        _ => return Ok(()),
    }
    let (rate, channels) = if name.ends_with("Mono") {
        ("GetSampleRate()", "L")
    } else {
        ("getSampleRate()", "LR")
    };
    for (band, sample, frequency) in paths {
        for ch in channels.chars() {
            let angle = format!("iir{band}Angle{ch}[count]");
            let position = format!("iir{band}Position{ch}[count]");
            let first = unique_offset(name, source, &format!("{angle} = ({angle}*"))?;
            let last = unique_offset(name, source, &format!("{position} = (({position}+"))?;
            let end = source
                .get(last..)
                .and_then(|s| s.find(';'))
                .filter(|_| first < last)
                .ok_or_else(|| source_changed(name, "incomplete angle filter"))?
                + last
                + 1;
            let lane = if band == "B" {
                sample.to_owned()
            } else {
                format!("{sample}{ch}")
            };
            let resonance = if frequency == "FT" { "FR" } else { "1." };
            source.insert_str(end, " }");
            source.insert_str(first,&format!(
                "{{ AngleDelays delays({angle},{position},{lane},{frequency},{resonance},{rate});\n"
            ));
        }
    }
    Ok(())
}
