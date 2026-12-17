//! Changes to the original level detectors. Every replacement must
//! match once in each C++ method, including the float path.
use super::replace;
use std::{fmt::Write as _, io};

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "Dynamics"
            | "DynamicsMono"
            | "CStrip"
            | "Logical4"
            | "PointyGuitar"
            | "PunchyGuitar"
            | "Smooth"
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
        "Dynamics" | "DynamicsMono" | "CStrip" | "PointyGuitar" | "PunchyGuitar" => {
            let channels: &[&str] = if name == "DynamicsMono" {
                &[""]
            } else {
                &["L", "R"]
            };
            for ch in channels {
                let detector = if matches!(name, "Dynamics" | "DynamicsMono") {
                    classic(name, source, ch)?;
                    "drySample"
                } else {
                    "inputSample"
                };
                gate(name, source, ch, detector)?;
            }
            Ok(())
        }
        "Logical4" => logical(source),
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

// Trigger on the monitored signal, which can differ from the
// sample passing through the gate. Keep the higher retrigger level.
fn gate(name: &str, source: &mut String, ch: &str, detector: &str) -> io::Result<()> {
    let input = format!("fabs({detector}{ch})");
    let hold = format!("gateroller{ch}");
    let length = format!("ZeroCross{ch}");
    replace(
        name,
        source,
        &format!("if (gate{ch} == 0.0)\n"),
        1,
        &format!("if ({hold} < 1.)\n"),
    )?;
    replace(
        name,
        source,
        &format!("if ({hold} == 0.0)"),
        1,
        &format!("if ({hold} < 1.)"),
    )?;
    if name != "CStrip" {
        replace(
            name,
            source,
            &format!("{input} > offthreshold"),
            1,
            &format!("{input} > ({length} <= 1 ? onthreshold : offthreshold)"),
        )?;
        replace(
            name,
            source,
            &format!("if ({hold} < 1.) {hold} = {length};"),
            1,
            &format!("if ({hold} < 1.) {hold} = fmax(1.0, {length});"),
        )?;
        replace(
            name,
            source,
            &format!("if ({hold} < {length}) {hold} = {length};"),
            1,
            &format!("if ({length} <= 1 || {hold} < {length}) {hold} = fmax(1.0, {length});"),
        )?;
    }
    replace(
        name,
        source,
        &format!("{hold} -= release;"),
        4,
        &format!("{hold}=fmax({hold}-release, {input}>onthreshold ? 1. : 0.);"),
    )
}

// The sign of the sample selects the gain. After 2,048 quiet frames
// also release the opposite gain without any boost.
fn classic(name: &str, source: &mut String, ch: &str) -> io::Result<()> {
    let dry = format!("if (fabs(inputSample{ch})<1.18e-23)");
    replace(
        name,
        source,
        &dry,
        1,
        &format!(
            "quiet{ch}=fabs(inputSample{ch})<1.18e-23 ? std::min(2049u,quiet{ch}+1) : 0; {dry}"
        ),
    )?;
    for (active, idle) in [("pos", "neg"), ("neg", "pos")] {
        let target = format!("target{active}{ch}");
        let update = format!("{target} += (input{active} * remainder);");
        replace(
            name,
            source,
            &update,
            1,
            &format!("{update} {target}=fmax({target},1e-30);"),
        )?;
        for bank in ['A', 'B'] {
            let gain = format!("control{bank}{active}{ch}");
            let other = format!("control{bank}{idle}{ch}");
            let update = format!("{gain} += (calc{active}*remainder);");
            replace(
                name,
                source,
                &update,
                1,
                &format!(
                    "{update}
                 {gain}=fmin(4.,{gain});
                 if(quiet{ch}>2048)
                    {other}={other}*divisor+(1./fmax(1.,target{idle}{ch}))*remainder;"
                ),
            )?;
        }
    }
    Ok(())
}

// Keep the original per-polarity updates and the left-to-right
// link. The ceiling applies to the stored result, after the attack.
fn logical(source: &mut String) -> io::Result<()> {
    let input = "inputSampleR = *in2;";
    let mut timing = String::from(
        r"inputSampleR = *in2;
        quietL = fabs(inputSampleL)<1.18e-23 ? std::min(2049u,quietL+1) : 0;
        quietR = fabs(inputSampleR)<1.18e-23 ? std::min(2049u,quietR+1) : 0;
        auto resume = [&](int stage,int ch,unsigned quiet,double& supply,
                          double& avg,double& nvg,std::initializer_list<double*> gains) {
            unsigned& lapse=idle[stage-1][ch];
            unsigned& skippedQuietFrames=missed[stage-1][ch];
            if(ratioselector<stage) {
                lapse=std::min(2048u,lapse+1);
                if(quiet>2048) skippedQuietFrames=std::min(2048u,skippedQuietFrames+1);
            } else if(lapse) {
                if(lapse>=2048) supply=0.;
                double retained=lapse>=2048 ? 0. : pow(127./128.,skippedQuietFrames);
                if(retained!=1.) {
                    avg*=retained;
                    nvg*=retained;
                    for(double* value:gains) *value=1.+(*value-1.)*retained;
                }
                lapse=skippedQuietFrames=0;
            }
        };
    ",
    );
    for (stage, index, limit) in [("", 0, 4), ("B", 1, 4), ("C", 2, 11)] {
        for (ch, side) in ["L", "R"].into_iter().enumerate() {
            let end = format!("{stage}{side}");
            if index > 0 {
                writeln!(
                    timing,
                    "resume({index},{ch},quiet{side},control{end},avg{end},nvg{end},
                    {{&targetpos{end},&targetneg{end},&controlApos{end},&controlAneg{end},
                      &controlBpos{end},&controlBneg{end}}});"
                )
                .expect("writing to a string cannot fail");
            }
            for bank in ["A", "B"] {
                for (active, idle) in [("pos", "neg"), ("neg", "pos")] {
                    let gain = format!("control{bank}{active}{end}");
                    let other = format!("control{bank}{idle}{end}");
                    let update = format!("{gain} += (calc{active}*remainder{stage});");
                    replace(
                        "Logical4",
                        source,
                        &update,
                        1,
                        &format!(
                            "{update}
                         {gain}=std::min({limit}.,{gain});
                         if(quiet{side}>2048) {{
                            const double release=1./std::max(1.,target{idle}{end});
                            {other}={other}*divisor{stage}+release*release*(1.-divisor{stage});
                         }}"
                        ),
                    )?;
                }
            }
        }
    }
    replace("Logical4", source, input, 1, &timing)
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
                "const bool bandsQuiet{ch} = fabs(*{input}) < 1.18e-23 &&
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
            &format!("if (!bandsQuiet{ch}) {{ {first}"),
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
