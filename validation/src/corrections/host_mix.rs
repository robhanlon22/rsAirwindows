//! Keep the original reconstruction filters on the effect return.
//! Add the dry sample only when the host frame is ready.
use super::{Path, replace};
use std::io;

pub(super) enum Mix {
    Doubler,
    Cabinet,
}

pub(super) fn for_processor(name: &str) -> Option<Mix> {
    match name {
        "StereoDoubler" | "Doublelay" => Some(Mix::Doubler),
        "BigAmp" | "FireAmp" | "GrindAmp" | "LeadAmp" | "LilAmp" | "MidAmp" => Some(Mix::Cabinet),
        _ => None,
    }
}

impl Mix {
    pub(super) fn apply(self, name: &str, source: &mut String, path: Path) -> io::Result<()> {
        let dither = match path {
            Path::Single => "//begin 32 bit stereo floating point dither",
            Path::Double => "//begin 64 bit stereo floating point dither",
            Path::AudioUnit => return Err(super::source_changed(name, "expected a VST method")),
        };
        for channel in ['L', 'R'] {
            let dry = format!("double drySample{channel} = inputSample{channel};");
            let blend = format!(
                "inputSample{channel} = (inputSample{channel} * wet) + (drySample{channel} * (1.0-wet));"
            );
            let mix = match self {
                Self::Doubler => {
                    replace(name, source, &dry, 1, "")?;
                    replace(
                        name,
                        source,
                        "cycle++;",
                        1,
                        &format!("{dry}\n        cycle++;"),
                    )?;
                    replace(name, source, &blend, 1, "")?;
                    blend
                }
                Self::Cabinet => {
                    // The direct path keeps the unattenuated dry sample.
                    let direct =
                        format!("const double direct{channel} = drySample{channel}*outputlevel;");
                    replace(name, source, &dry, 1, &format!("{dry}\n        {direct}"))?;
                    let send = format!(
                        r"{{
                const double sample = drySample{channel};
                const double level = fabs(sample);
                const double feed = level <= 2.0 ? sample : copysign(2.5 - 0.25 / (level - 1.5), sample);
                inputSample{channel} = inputSample{channel} * wet + feed * (1.0 - wet);
            }}"
                    );
                    replace(name, source, &blend, 1, &send)?;
                    let cab = format!("lastCabSample{channel}*randy)");
                    let old = format!("{cab})*wet)+(drySample{channel}*(1.0-wet)))*outputlevel;");
                    replace(name, source, &old, 1, &format!("{cab})))*outputlevel;"))?;
                    format!(
                        "inputSample{channel} = inputSample{channel}*wet + direct{channel}*(1.0-wet);"
                    )
                }
            };
            replace(name, source, dither, 1, &format!("{mix}\n        {dither}"))?;
        }
        if matches!(self, Self::Doubler) {
            super::automation::smooth(name, source, "double drySampleL = inputSampleL;", &["wet"])?;
        }
        Ok(())
    }
}
