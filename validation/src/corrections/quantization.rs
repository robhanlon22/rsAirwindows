//! Keep both signed accumulators, the C++ slope histories and the
//! original digit scoring. Each test case has a fresh host process.

use super::replace;
use std::{fmt::Write as _, io};

const GUARD: &str = "std::nextafter(float(UINT32_MAX*1.18e-17),1.f)";

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "DitherMeDiskers"
            | "DitherMeTimbers"
            | "RawGlitters"
            | "RawTimbers"
            | "Dark"
            | "Beam"
            | "StudioTan"
            | "Monitoring"
            | "Monitoring2"
            | "Monitoring3"
            | "Mastering"
            | "Mastering2"
            | "MasteringMono"
            | "NotJustAnotherDither"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    if !applies(name) {
        return Ok(());
    }
    let mastering = matches!(name, "Mastering" | "Mastering2" | "MasteringMono");
    let channels = if name == "MasteringMono" { "L" } else { "LR" };
    if matches!(name, "Dark" | "Beam" | "Monitoring2" | "Monitoring3") || mastering {
        // Shift every supported tap even when the current sample rate
        // reads a shorter span. Mastering has both Dark and Ten Nines.
        replace(
            name,
            source,
            "for(int x = depth; x >=0; x--)",
            channels.len() * if mastering { 2 } else { 1 },
            "for(int x = 97; x >=0; x--)",
        )?;
    }
    if mastering {
        mastering_modes(name, source, channels)?;
    }
    if matches!(name, "Monitoring" | "Monitoring2" | "Monitoring3") {
        monitor(name, source)?;
    }
    for c in channels.chars() {
        let input = format!("inputSample{c}");
        let last = format!("lastSample{c}");
        let shaped = format!("shapedSample{c}");
        if matches!(name, "Dark" | "Beam" | "Monitoring2") || mastering {
            next_step(name, source, &input, 1)?;
        }
        if matches!(
            name,
            "DitherMeDiskers" | "DitherMeTimbers" | "RawGlitters" | "RawTimbers" | "StudioTan"
        ) {
            next_step(name, source, &last, if name == "StudioTan" { 2 } else { 1 })?;
        }
        if name == "Monitoring3" || mastering {
            next_step(name, source, &shaped, 1)?;
            for side in ["Odd", "Even"] {
                let selected = format!("correction = NS{side}{c};");
                replace(
                    name,
                    source,
                    &selected,
                    1,
                    &format!(
                        "NSOdd{c} = std::clamp<double>(NSOdd{c}, -depth, depth);
                     NSEven{c} = std::clamp<double>(NSEven{c}, -depth, depth);
                     {selected}"
                    ),
                )?;
            }
        }
        if matches!(name, "StudioTan" | "Monitoring" | "NotJustAnotherDither") || mastering {
            // This is the upper integer the histogram actually evaluated.
            replace(
                name,
                source,
                &format!("floor({input}+1)"),
                1,
                &format!("ceil({input})"),
            )?;
        }
        if name == "NotJustAnotherDither" {
            let scale = format!("{input} *= scaleFactor;");
            replace(
                name,
                source,
                &scale,
                1,
                &format!(
                    "if ({input}==0. || (scaleFactor<32768. && fabs({input})<={GUARD})) {{
                    {input}=0.; noiseShaping{c}=0.;
                }}
                {scale}"
                ),
            )?;
        }
    }
    Ok(())
}

fn next_step(name: &str, source: &mut String, sample: &str, count: usize) -> io::Result<()> {
    replace(
        name,
        source,
        &format!("floor({sample}+1.0)"),
        count,
        &format!("(floor({sample})+1.)"),
    )
}

fn monitor(name: &str, source: &mut String) -> io::Result<()> {
    let mut setup = String::new();
    let mut before = String::new();
    for (c, mute) in [('L', 9), ('R', 10)] {
        if name == "Monitoring2" {
            writeln!(setup, "static unsigned idle{c}=0;").expect("write to string");
        }
        let reset = match name {
            "Monitoring" => format!(
                r"const double target[]={{1000,301,176,125,97,79,67,58,51,46,1000}};
                std::copy_n(target,11,byn{c}); noiseShaping{c}=0.;"
            ),
            "Monitoring2" => format!("for (auto& x : darkSample{c}) x=0.; idle{c}=0;"),
            _ => format!("for (auto& x : darkSample{c}) x=0.; NSOdd{c}=NSEven{c}=prevShape{c}=0.;"),
        };
        writeln!(
            setup, "if ((processing==1)!=(lastMode==1) || (processing=={mute} && lastMode!={mute})) {{ {reset} }}"
        ).expect("write to string");
        writeln!(
            before,
            "if (fabs(inputSample{c})<1.18e-23) inputSample{c}=0.;"
        )
        .expect("write to string");
        if name == "Monitoring2" {
            quiet_history(&mut before, c, "(processing == kDKCD ? 32768. : 8388608.)");
        }
    }
    replace(
        name,
        source,
        "lastMode = processing;",
        1,
        &format!("{setup} lastMode=processing;"),
    )?;
    let (marker, count) = if name == "Monitoring" {
        ("if (processing == 1) {", 1)
    } else {
        ("if (processing == kDKCD) {", 2)
    };
    super::check_occurrences(name, source, marker, count)?;
    *source = source.replacen(marker, &format!("{before} {marker}"), 1);
    if name == "Monitoring" {
        for c in ['L', 'R'] {
            let marker = format!("inputSample{c} -= noiseShaping{c};");
            replace(
                name,
                source,
                &marker,
                1,
                &format!("if (inputSample{c}==0.) noiseShaping{c}=0.; {marker}"),
            )?;
        }
    }
    Ok(())
}

fn quiet_history(setup: &mut String, c: char, steps: &str) {
    writeln!(
        setup,
        "if (float(fabs(inputSample{c})*{steps})>=0.5f) idle{c}=0;
        else if (idle{c}<2048) ++idle{c};
        else {{ for (auto& x : darkSample{c}) x=0.; inputSample{c}=0.; }}"
    )
    .expect("write to string");
}

fn mastering_modes(name: &str, source: &mut String, channels: &str) -> io::Result<()> {
    // The AU menu starts at one. Stereo's normalized selection starts at zero.
    let mode = if name == "MasteringMono" {
        "dither"
    } else {
        "dither + 1"
    };
    let mut setup = String::new();
    let mut quiet = String::new();
    let mut njad = String::new();
    for c in channels.chars() {
        writeln!(
            setup,
            "static unsigned idle{c}=0;
            if ({mode}!=1) idle{c}=0;
            if ({mode}!=2) NSOdd{c}=NSEven{c}=prevShape{c}=0.;
            if ({mode}>2) for (auto& x : darkSample{c}) x=0.;
            if ({mode}!=5) noiseShaping{c}=0.;"
        )
        .expect("write to string");
        quiet_history(&mut quiet, c, "8388608.");
        writeln!(
            njad,
            "if (fabs(inputSample{c})<1.18e-23) inputSample{c}=0.;"
        )
        .expect("write to string");
        replace(
            name,
            source,
            &format!("inputSample{c} = fpd{c} * 1.18e-17;"),
            1,
            &format!("inputSample{c}=fpd{c} * (({mode}==1 || {mode}==5) ? 1.18e-37 : 1.18e-17);"),
        )?;
    }
    let marker = format!("switch ({mode})");
    replace(name, source, &marker, 1, &format!("{setup} {marker}"))?;
    replace(name, source, "case 1:", 1, &format!("case 1: {quiet}"))?;
    replace(name, source, "case 5:", 1, &format!("case 5: {njad}"))
}
