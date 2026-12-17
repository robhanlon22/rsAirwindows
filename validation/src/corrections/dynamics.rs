//! Changes to the original level detectors. Every replacement must
//! match once in each C++ method, including the float path.
use super::replace;
use std::io;

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "Smooth"
            | "Preponderant"
            | "curve"
            | "Recurve"
            | "curvemono"
            | "kCathedral"
            | "kChamberAR"
            | "kPlateA"
            | "kPlateB"
            | "kPlateC"
            | "kPlateD"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    match name {
        "Smooth" => smooth(source),
        "Preponderant" => balance(source),
        "curve" | "Recurve" => {
            let maximum = if name == "curve" { 1. } else { 2. };
            recover(name, source, "gain", maximum, "L", "R")
        }
        "curvemono" => {
            replace(
                name,
                source,
                "\tgain = 1.0;",
                1,
                "\tgain = 1.0; recoverGain = {};",
            )?;
            recover(name, source, "gain", 1., "", "")
        }
        "kPlateA" | "kPlateB" | "kPlateC" | "kPlateD" | "kCathedral" | "kChamberAR" => {
            if name.starts_with("kPlate") {
                recover(name, source, "gainIn", 1., "L", "R")?;
            }
            for ch in ["L", "R"] {
                recover(name, source, &format!("gainOut{ch}"), 1., ch, ch)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn smooth(source: &mut String) -> io::Result<()> {
    for channel in ["L", "R"] {
        for stage in 'A'..='E' {
            let gain = format!("gain{stage}{channel}");
            let update = format!("{gain} *= (1.0 - chase);");
            replace(
                "Smooth",
                source,
                &update,
                1,
                &format!(
                    "if(chase<2e-5) {{
                    const double difference = {gain}-1.;
                    const double depth = 1.-chase/2e-5;
                    const double tiny = chase==0. ? 1e-12 : 1e-30;
                    {gain} = fabs(difference)<tiny ? 1. : 1.+difference*(1.-depth*depth/128.);
                }}
                {update}"
                ),
            )?;
            replace(
                "Smooth",
                source,
                &format!("if ({gain} < 0.0)"),
                1,
                &format!("if ({gain} < 1e-100)"),
            )?;
        }
    }
    Ok(())
}

fn balance(source: &mut String) -> io::Result<()> {
    for (ch, input) in [("L", "in1"), ("R", "in2")] {
        let update = format!("quickness{ch} *= (1.0-chase);");
        replace(
            "Preponderant",
            source,
            &update,
            1,
            &format!(
                "const bool rest{ch} = fabs(*{input}) < 1.18e-23 &&
                 bassTrack{ch}<=quickness{ch} && midTrack{ch}<=quickness{ch} &&
                 highTrack{ch}<=quickness{ch};
             {update}"
            ),
        )?;
        let first = format!("if (bassTrack{ch} > midTrack{ch})");
        let last = format!("if (highBalance{ch} > 0.618033988749894848204586)");
        replace(
            "Preponderant",
            source,
            &first,
            1,
            &format!("if (!rest{ch}) {{ {first}"),
        )?;
        replace("Preponderant", source, &last, 1, &format!("}} {last}"))?;
    }
    Ok(())
}

fn recover(
    name: &str,
    source: &mut String,
    gain: &str,
    maximum: f64,
    left: &str,
    right: &str,
) -> io::Result<()> {
    let first = format!("inputSample{left} *= {gain};");
    let last = format!(
        "{gain} += sin((fabs(inputSample{right}*4)>1)?4:fabs(inputSample{right}*4))*pow(inputSample{right},4);"
    );
    let state = format!("recover_{gain}");
    let peak = if left == right {
        format!("fabs(inputSample{left})")
    } else {
        "std::max(fabs(inputSampleL),fabs(inputSampleR))".to_owned()
    };
    let (before, room) = if gain.starts_with("gainOut") {
        let scale = match name {
            "kCathedral" => 4,
            "kChamberAR" => 1,
            _ => 2,
        };
        (
            format!("const double room_{gain}={peak}*{scale};"),
            format!(",room_{gain},std::max(fabs(drySampleL),fabs(drySampleR))"),
        )
    } else {
        (String::new(), String::new())
    };
    // Each VST comparison process owns one instance. The AU comparison
    // has two independent mono kernels, so those counters live in the kernel.
    let setup = if name == "curvemono" {
        format!("auto& {state}=recoverGain;")
    } else {
        format!("static GainRecovery {state};")
    };
    replace(
        name,
        source,
        &first,
        1,
        &format!("{setup} {before} {first}"),
    )?;
    replace(
        name,
        source,
        &last,
        1,
        &format!("{last} {state}.update({gain},{peak},{maximum}{room});"),
    )
}
