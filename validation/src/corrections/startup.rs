//! Seed every control from the original C++ target calculation on first use.
//! Keep the original interpolation for moving targets.
use super::{check_occurrences, replace, unique_offset};
use std::io;

/// Each source groups three control points and the current value together.
pub(super) fn controls(name: &str) -> Option<usize> {
    Some(match name {
        "ConsoleR" => 16,
        "ConsoleRMono" => 15,
        "ConsoleX3" => 14,
        "ConsoleX3Mono" => 13,
        "PurestConsole4Mono" => 1,
        "PurestConsole4" | "PurestConsole4Buss" | "PurestConsole4Channel" | "Spiral3" | "Weave" => {
            2
        }
        "TapeHack3" => 3,
        _ => return None,
    })
}

pub(super) fn mono_ramp(name: &str) -> bool {
    matches!(
        name,
        "Console9ChannelMono" | "Console9BussMono" | "RingModulatorMono"
    )
}

pub(super) fn block_ramp(name: &str) -> bool {
    mono_ramp(name)
        || matches!(
            name,
            "AngleFilter"
                | "ChimeyGuitar"
                | "Console6Channel"
                | "Console8BussOut"
                | "Console8ChannelOut"
                | "Console8LiteBuss"
                | "Console8LiteChannel"
                | "Console8SubOut"
                | "Console9Buss"
                | "Console9Channel"
                | "ConsoleHBuss"
                | "ConsoleHChannel"
                | "ConsoleHPre"
                | "ConsoleLABuss"
                | "ConsoleLAChannel"
                | "ConsoleMCBuss"
                | "ConsoleMCChannel"
                | "ConsoleMDBuss"
                | "ConsoleMDChannel"
                | "ConsoleX2Buss"
                | "ConsoleX2Channel"
                | "ConsoleX2Pre"
                | "ConsoleXBuss"
                | "ConsoleXChannel"
                | "ConsoleXPre"
                | "Dattorro"
                | "DeBez"
                | "DeRez3"
                | "Donut"
                | "Fracture2"
                | "Galactic2"
                | "Isolator2"
                | "Isolator3"
                | "Pear2"
                | "Pockey"
                | "PurestDualPan"
                | "RingModulator"
                | "Stonefire"
                | "Suzan"
                | "TakeCare"
                | "X2Buss"
                | "YBandpass"
                | "YHighpass"
                | "YLowpass"
                | "YNotch"
                | "ZAcidLowpass"
                | "ZBandpass2"
                | "ZHighpass2"
                | "ZLowpass2"
                | "ZNotch2"
                | "ZRegion2"
        )
}

/// The first render has no preceding block. Use the response computed
/// by the original plug-in, then restore its usual interpolation.
fn first_response(name: &str, source: &mut String) -> io::Result<()> {
    let (sample_loop, frames) = if mono_ramp(name) {
        ("while (nSampleFrames-- > 0)", "nSampleFrames")
    } else {
        ("while (--sampleFrames >= 0)", "sampleFrames")
    };
    let position = format!("(double){frames}/inFramesToProcess");
    let start = unique_offset(name, source, sample_loop)?;
    let weight = unique_offset(name, source, &format!("{position};"))?;
    if weight <= start {
        return Err(super::source_changed(name, "ramp outside the sample loop"));
    }
    source.replace_range(
        weight..weight + position.len(),
        &format!("interpolate ? {position} : 0.0"),
    );
    source.insert_str(
        start,
        &format!(
            "const bool interpolate = controlsReady;
        controlsReady = controlsReady || {frames} > 0;
        "
        ),
    );
    Ok(())
}

// Rounding a fixed increment can change which input reaches the next clock tick.
fn hold_steady(name: &str, source: &mut String) -> io::Result<()> {
    let quantities: &[&str] = match name {
        "ChimeyGuitar" => &["bezRez"],
        "DeBez" | "DeRez3" => &["rez", "bit", "wet"],
        "Fracture2" => &["density", "threshold", "output", "wet"],
        "Pockey" => &["freq", "rez"],
        "RingModulator" => &["incL", "incR"],
        "RingModulatorMono" => &["inc"],
        "TakeCare" => &["derez", "out", "wet"],
        "ZAcidLowpass" => &["cutoff"],
        _ => return Ok(()),
    };
    for q in quantities {
        let ramp = format!("({q}A*temp)+({q}B*(1.0-temp))");
        let held = format!("({q}A == {q}B ? {q}B : {ramp})");
        replace(name, source, &ramp, 1, &held)?;
    }
    Ok(())
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    const CLOCK: &str = "if (bezier[bezier_cycle] > bezierTrim) {bezier[bezier_cycle] = 0.0;";
    const END: &str = "//end expensive control calculations";
    if block_ramp(name) {
        first_response(name, source)?;
        return hold_steady(name, source);
    }
    let Some(count) = controls(name) else {
        return Ok(());
    };
    let start = unique_offset(name, source, CLOCK)?;
    let end = unique_offset(name, source, END)?;
    if end <= start {
        return Err(super::source_changed(
            name,
            "control calculation is out of order",
        ));
    }
    check_occurrences(name, &source[start..end], "_C]", count)?;
    let compressor = match name {
        "ConsoleX3" | "ConsoleX3Mono" | "ConsoleR" | "ConsoleRMono" => "bezComp[bez_comp] = 1.0;",
        _ => "",
    };
    let seed = format!(
        r"if (!controlsReady) {{
            static_assert(bezier_cycle == {count} * 4);
            for (int i = 0; i < bezier_cycle; i += 4)
                bezier[i+3] = bezier[i+2] = bezier[i+1] = bezier[i];
            {compressor}
            controlsReady = true;
        }}
        "
    );
    if matches!(name, "ConsoleX3" | "ConsoleX3Mono") {
        // A rounded-off 1.0 can turn the low-pass on again. Only override
        // a stationary curve. The middle point can still carry a reversal.
        replace(
            name,
            source,
            "//end Bezier control smoothing engine",
            1,
            r"
        for (int i=0; i < bezier_cycle; i+=4)
            if (bezier[i] == bezier[i+1] && bezier[i+1] == bezier[i+2])
                bezier[i+3] = bezier[i];",
        )?;
    }
    source.insert_str(end, &seed);
    source.replace_range(
        start..start + CLOCK.len(),
        "if (!controlsReady || bezier[bezier_cycle] > bezierTrim) {
            bezier[bezier_cycle] = controlsReady ? 0.0 : bezierRez;",
    );
    Ok(())
}
