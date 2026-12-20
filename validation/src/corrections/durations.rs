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
            | "Dattorro"
            | "Donut"
            | "Suzan"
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
                &format!("{tick}\n inputSampleL *= limitOut;"),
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
            replace(name, source, &start, 1, &format!("{tick}\n {start}"))?;
            replace(
                name,
                source,
                &finish,
                1,
                &format!("}}\n {reset}\n {finish}"),
            )
        }
        "OrbitKick" | "OrbitKickMono" => {
            let (start, finish, output) = if mono {
                (
                    "if ((inputSample > speed",
                    "inputSample = orbit*2.0;",
                    "inputSample",
                )
            } else {
                (
                    "if ((inputSampleL > speed",
                    "inputSampleL = inputSampleR = orbit * 2.0;",
                    "inputSampleL = inputSampleR",
                )
            };
            replace(name, source, "0.001/overallscale", 1, "0.001")?;
            replace(name, source, start, 1, &format!("{tick}\n {start}"))?;
            replace(
                name,
                source,
                finish,
                1,
                &format!("detector.push(orbit*2.0); }}\n {output} = detector.output();"),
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
                   const double previousSlewL=slewL.push(inputSampleL,getSampleRate()/44100.);
                   const double previousSlewR=slewR.push(inputSampleR,getSampleRate()/44100.);"
                ),
            )
        }
        "SlewSonic" => replace(
            name,
            source,
            "trim = 2.302585092994045684017991;",
            1,
            "trim = 2.302585092994045684017991 * (getSampleRate()/44100.);",
        ),
        "Dattorro" | "Suzan" | "Donut" => state_variable(name, source),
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

// Retain the internal integrator order and the mirrored band source in
// Suzan. Find the host coefficient from the original normalized center.
fn state_variable(name: &str, source: &mut String) -> io::Result<()> {
    let control = if name == "Donut" { "C" } else { "A" };
    replace(
        name,
        source,
        &format!("freqB = pow({control},overallscale+1.0)"),
        1,
        &format!("freqB = pow({control},2.0)"),
    )?;
    replace(
        name,
        source,
        "while (--sampleFrames >= 0)",
        1,
        r"
        auto matchCenter = [&](double &f, double d) {
            if (overallscale == 1.) return 0.;
            double radians = atan2(f,sqrt(4.-2.*f*d-f*f));
            double s = sin(radians/overallscale);
            double previous = f;
            f = 4.*s/(sqrt(4.+d*d*s*s)+d*s);
            return 0.5*(previous-f);
        };
        while (--sampleFrames >= 0)",
    )?;
    if name == "Donut" {
        replace(name, source, "6.0) / overallscale;", 2, "6.0);")?;
        replace(name, source, "0.004/overallscale", 2, "0.004")?;
        replace(
            name,
            source,
            "double ctrl = fabs(inputSampleL);",
            1,
            "double dl=inputSampleL, dr=inputSampleR;
             bool tick=detector.tick(dl,dr,getSampleRate());
             double ctrl=fabs(dl);
             if (tick) {",
        )?;
        replace(
            name,
            source,
            "ctrl = fabs(inputSampleR);",
            1,
            "ctrl=fabs(dr); if(tick) {",
        )?;
        replace(
            name,
            source,
            "double CB = (bezCompL",
            1,
            "} double CB = (bezCompL",
        )?;
        replace(name, source, "CB = (bezCompR", 1, "} CB = (bezCompR")?;
    } else {
        replace(
            name,
            source,
            "const double freq = (freqA",
            1,
            "double freq = (freqA",
        )?;
        replace(
            name,
            source,
            "moveState(0, freq, reso,",
            1,
            "const double shift=matchCenter(freq,reso);\n moveState(0, freq, reso,",
        )?;
    }
    for (i, ch) in ['L', 'R'].into_iter().enumerate() {
        if name == "Donut" {
            let marker = format!("moveState({i}, mFreq, mReso,");
            let decl = if i == 0 { "double " } else { "" };
            replace(
                name,
                source,
                &marker,
                1,
                &format!("{decl}shift=matchCenter(mFreq,mReso);\n {marker}"),
            )?;
        }
        if name == "Suzan" {
            for stage in ["A", "B"] {
                let marker = format!("(low{stage}{ch}-sin(");
                replace(
                    name,
                    source,
                    &marker,
                    1,
                    &format!("(low{stage}{ch}-shift*band{stage}{ch}-sin("),
                )?;
            }
            replace(
                name,
                source,
                &format!("(lowC{ch}+sin("),
                1,
                &format!("(lowC{ch}+shift*bandB{ch}+sin("),
            )?;
        } else {
            replace(
                name,
                source,
                &format!("(low{ch}-sin("),
                1,
                &format!("(low{ch}-shift*band{ch}-sin("),
            )?;
        }
    }
    Ok(())
}
