//! Restore the physical time represented by sample differences and
//! detector iterations in the temporary C++ reference.
use super::replace;
use std::io;

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "Surge"
            | "SurgeMono"
            | "SurgeTide"
            | "SurgeTideMono"
            | "OrbitKick"
            | "OrbitKickMono"
            | "BrassRider"
            | "SlewOnly"
            | "Ditherbox"
            | "Monitoring"
            | "Monitoring2"
            | "Monitoring3"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    let mono = name.ends_with("Mono");
    let tick = if mono {
        "if (detector.tick(inputSample, GetSampleRate())) {"
    } else {
        "if (detector.tick(inputSampleL, inputSampleR, getSampleRate())) {"
    };
    match name {
        "BrassRider" => {
            replace(
                name,
                source,
                "inputSampleL *= limitOut;",
                1,
                &format!(
                    "detector.settings.push_back({{limitOut,0.,0.}});\n{tick}\n
                const double limitOut=detector.at(getSampleRate())[0];
                inputSampleL *= limitOut;"
                ),
            )?;
            replace(
                name,
                source,
                "inputSampleL = (drySampleL * (1.0-wet))",
                1,
                "}\n inputSampleL = (drySampleL * (1.0-wet))",
            )
        }
        "Surge" | "SurgeMono" | "SurgeTide" | "SurgeTideMono" => {
            let (left, reset) = if mono {
                ("inputSample", "inputSample = drySample * 8.0 * intensity;")
            } else {
                (
                    "inputSampleL",
                    "inputSampleL = drySampleL * 8.0 * intensity;
                                   inputSampleR = drySampleR * 8.0 * intensity;",
                )
            };
            let chase = if name.starts_with("SurgeTide") {
                "chaseC"
            } else {
                "chaseMax"
            };
            let start = format!("{left} *= 8.0;");
            let finish = format!("{left} *= {chase};");
            let rate = if mono {
                "GetSampleRate()"
            } else {
                "getSampleRate()"
            };
            replace(
                name,
                source,
                &format!("overallscale *= {rate};"),
                1,
                "overallscale = 1.0;",
            )?;
            replace(
                name,
                source,
                &start,
                1,
                &format!(
                    "detector.settings.push_back({{intensity,attack,decay}});\n{tick}\n
            const auto timing=detector.at({rate});
            const double intensity=timing[0],attack=timing[1],decay=timing[2];\n{start}"
                ),
            )?;
            replace(
                name,
                source,
                &finish,
                1,
                &format!("}}\n {reset}\n {finish}"),
            )
        }
        "OrbitKick" | "OrbitKickMono" => {
            replace(name, source, "0.001/overallscale", 1, "0.001")?;
            replace(
                name,
                source,
                "// trigger threshold",
                1,
                "threshold = fmax(threshold, std::nextafter(1.18e-23, 0.));",
            )?;
            replace(
                name,
                source,
                "speed /= (drop+(speed*zone*start));",
                1,
                "speed /= (drop+(speed*zone*start)); if(speed < std::numeric_limits<double>::min()) speed=0.;",
            )
        }
        "SlewOnly" | "Ditherbox" | "Monitoring" | "Monitoring2" | "Monitoring3" => {
            // Preserve the whole design interval. Merely scaling a one-frame
            // difference matches a ramp but shifts the treble response.
            for ch in ['L', 'R'] {
                let slot = if name == "Ditherbox" {
                    format!("before{ch}")
                } else {
                    format!("lastSample{ch}")
                };
                replace(
                    name,
                    source,
                    &format!("(inputSample{ch} - {slot})*trim"),
                    1,
                    &format!("(inputSample{ch} - previousSlew{ch})*trim"),
                )?;
            }
            let noise = if name.starts_with("Monitoring") {
                "fpdR * 1.18e-37;"
            } else {
                "fpdR * 1.18e-17;"
            };
            replace(
                name,
                source,
                noise,
                1,
                &format!(
                    "{noise}
                   static TimedHistory slewL,slewR;
                   const double previousSlewL=slewL.slew(inputSampleL,getSampleRate());
                   const double previousSlewR=slewR.slew(inputSampleR,getSampleRate());"
                ),
            )
        }
        "XNotch" => replace(
            name,
            source,
            "if (biquadA[0] < 0.0003) biquadA[0] = 0.0003;",
            1,
            "biquadA[0] = fmax(biquadA[0], 0.0003*44100./getSampleRate());",
        ),
        "ZLowpass" | "ZHighpass" | "ZNotch" | "ZBandpass" | "ZLowpass2" | "ZHighpass2"
        | "ZNotch2" | "ZBandpass2" => {
            let freq = if name.ends_with('2') { "biq_freq" } else { "0" };
            let bank = format!("biquadA[{freq}]");
            let (order, range, floor) = match name.trim_end_matches('2') {
                "ZLowpass" => (3, 18930, "0.00162"),
                "ZHighpass" => (4, 9500, "0.00076"),
                "ZNotch" => (3, 4700, "0.0009963"),
                _ => (4, 14300, "0.00079"),
            };
            replace(
                name,
                source,
                &format!("{bank} = ((pow(B,{order})*{range}.0)/getSampleRate())+{floor};"),
                1,
                &format!(
                    "const double design = pow(B,{order})*{range}.0/44100.+{floor};\n{bank} = design / ((1./44100.) * getSampleRate());"
                ),
            )?;
            replace(name, source, &format!("3.712*{bank}"), 1, "3.712*design")
        }
        "XRegion" | "ZRegion" | "ZRegion2" => {
            replace(
                name,
                source,
                "*20000.0)/getSampleRate();",
                5,
                "*20000.0)/44100.;",
            )?;
            let freq = if name.ends_with('2') { "biq_freq" } else { "0" };
            for suffix in ["", "A", "B", "C", "D"] {
                let bank = format!("biquad{suffix}[{freq}]");
                let factor = format!("0.75+({bank}*D*37.0);");
                replace(
                    name,
                    source,
                    &factor,
                    1,
                    &format!("{factor}\n{bank} /= ((1./44100.) * getSampleRate());"),
                )?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}
