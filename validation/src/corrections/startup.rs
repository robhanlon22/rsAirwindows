//! Seed every control from the original C++ target calculation on first use.
//! Keep its usual cycle, rounding and later changes intact.
use super::{check_occurrences, unique_offset};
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

pub(super) fn block_filter(name: &str) -> bool {
    matches!(
        name,
        "Isolator2"
            | "Isolator3"
            | "YBandpass"
            | "YHighpass"
            | "YLowpass"
            | "YNotch"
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
    const LOOP: &str = "while (--sampleFrames >= 0)";
    const WEIGHT: &str = "(double)sampleFrames/inFramesToProcess;";
    let start = unique_offset(name, source, LOOP)?;
    let weight = unique_offset(name, source, WEIGHT)?;
    if weight <= start {
        return Err(super::source_changed(name, "ramp outside the sample loop"));
    }
    source.replace_range(
        weight..weight + WEIGHT.len(),
        "interpolate ? (double)sampleFrames/inFramesToProcess : 0.0;",
    );
    source.insert_str(
        start,
        "const bool interpolate = controlsReady;
        controlsReady = controlsReady || sampleFrames > 0;
        ",
    );
    Ok(())
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    const CLOCK: &str = "if (bezier[bezier_cycle] > bezierTrim) {bezier[bezier_cycle] = 0.0;";
    const END: &str = "//end expensive control calculations";
    if block_filter(name) {
        return first_response(name, source);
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
    source.insert_str(end, &seed);
    source.replace_range(
        start..start + CLOCK.len(),
        "if (!controlsReady || bezier[bezier_cycle] > bezierTrim) {
            bezier[bezier_cycle] = controlsReady ? 0.0 : bezierRez;",
    );
    Ok(())
}
