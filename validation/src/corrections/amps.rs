//! Keep the preamp and low-pass corrections separate from the dry blend.
use super::{check_occurrences, replace, unique_offset};
use std::io;

const FIRST_FILTER: &str = "double outSample = (inputSampleL * fixA[fix_a0]) + fixA[fix_sL1];";

const PREAMP: &str = r"
        if (fabs(inputSampleL) > 8.) inputSampleL = copysign(16. - 64./fabs(inputSampleL), inputSampleL);
        if (fabs(inputSampleR) > 8.) inputSampleR = copysign(16. - 64./fabs(inputSampleR), inputSampleR);
";

const FILTER: &str = r"const auto ampLoss = [](double input, unsigned &quiet) {
        const double level = fabs(input) * 1024.;
        if (level >= 1.) quiet = 0;
        else if (quiet < 2049) ++quiet;
        if (quiet <= 2048) return 0.;
        return (1. - level) * (1. - level) / 80.;
    };
    const auto ampLowpass = [](double state, double signal, double k, double loss, double eq) {
        const double slow = fmax(0., 1. - 512. * eq);
        state *= 1. - loss * slow * slow;
        const double feedback = 1.0-k;
        if (feedback == 1.0) return fabs(state) < 1.e-30 ? 0.0 : state*(127.0/128.0);
        if (k < 0.00002) {
            const double depth = 1.0-k/0.00002;
            state = fabs(state) < 1.e-30 ? 0.0 : state*(1.0-depth*depth/128.0);
        }
        return state*feedback + signal*k;
    };";

// The VST sources use this equation for both the tone stack and
// the speaker send and return. Preserve the coefficient and drive
// of each stage, including the offset-dependent bass filters.
fn lowpass(line: &str) -> Option<String> {
    let (state, update) = line.trim().split_once(" = (")?;
    if !state.starts_with("iir") {
        return None;
    }
    let update = update.strip_prefix(state)?.strip_prefix(" * (1.0 - ")?;
    let (k, drive) = update.split_once(")) + (")?;
    let (input, weight) = drive.strip_suffix(");")?.split_once(" * ")?;
    let k = k.trim();
    if k != weight.trim() {
        return None;
    }
    let side @ ('L' | 'R') = state.chars().last()? else {
        return None;
    };
    // The damping follows the base cutoff, before the signal-dependent offset.
    let base = match k {
        "EQ" | "BEQ" | "toneEQ" => k,
        "(offsetL * EQ)" | "(offsetR * EQ)" => "EQ",
        "(offsetL * BEQ)" | "(offsetR * BEQ)" => "BEQ",
        _ => return None,
    };
    Some(format!(
        "        {state} = ampLowpass({state}, {input}, {k}, loss{side}, {base});"
    ))
}

// Both original branches write the same speaker feed. Reuse one
// 257-slot line across phases. CrickBass still uses flip in the combo.
fn speaker(name: &str, source: &mut String) -> io::Result<()> {
    let feed = match name {
        "BigAmp" | "CrickBass" => "iirSampleH",
        "MidAmp" => "iirSampleF",
        "FireAmp" | "LeadAmp" => "iirSpkA",
        _ => return Ok(()),
    };
    replace(name, source, "count = 128;", 1, "count = 256;")?;
    replace(
        name,
        source,
        "if (count < 0 || count > 128)",
        1,
        r"
        const auto reflect = [this](const double *line, int tap) {
            const int early = (tap + 1) / 2 * 2;
            const int late = tap / 2 * 2 + 130;
            const int nearCount = (tap % 2) ? tap + 1 : 129 - tap;
            return (line[(count + early) % 257] * nearCount
                  + line[(count + late) % 257] * (129 - nearCount)) / 129.;
        };
        if (count < 0 || count > 256)",
    )?;
    let channels = if name == "CrickBass" { "L" } else { "LR" };
    for ch in channels.chars() {
        for phase in ["Odd", "Even"] {
            let line = format!("{phase}{ch}");
            let write = format!("{line}[count+128] = {line}[count] = {feed}{ch};");
            replace(
                name,
                source,
                &write,
                1,
                &format!("Even{ch}[count] = {feed}{ch};"),
            )?;
            for tap in ["down", "side", "diagonal"] {
                if tap == "diagonal" && name == "MidAmp" {
                    continue;
                }
                replace(
                    name,
                    source,
                    &format!("{line}[count+{tap}]"),
                    1,
                    &format!("reflect(Even{ch}, {tap})"),
                )?;
            }
        }
    }
    Ok(())
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    speaker(name, source)?;
    if matches!(name, "BigAmp" | "MidAmp" | "LilAmp") {
        for ch in ['L', 'R'] {
            let skew = format!("skew{ch} *= inputSample{ch};");
            replace(
                name,
                source,
                &skew,
                1,
                &format!("{skew} skew{ch} *= consoleEngagement(A);"),
            )?;
        }
    }
    // Capture the original dry samples first. CrickBass has no dry branch.
    if matches!(
        name,
        "BigAmp" | "MidAmp" | "LilAmp" | "CrickBass" | "GrindAmp" | "LeadAmp"
    ) {
        let offset = unique_offset(name, source, FIRST_FILTER)?;
        source.insert_str(offset, PREAMP);
    }
    let per_channel = match name {
        "BigAmp" => 10,
        "MidAmp" => 8,
        "LilAmp" => 5,
        "FireAmp" => 16,
        "LeadAmp" => 15,
        _ => return Ok(()),
    };
    let mut fixed = String::with_capacity(source.len());
    for line in source.lines() {
        if let Some(filter) = lowpass(line) {
            fixed.push_str(&filter);
        } else {
            fixed.push_str(line);
        }
        fixed.push('\n');
    }
    for marker in ["L = ampLowpass(", "R = ampLowpass("] {
        check_occurrences(name, &fixed, marker, per_channel)?;
    }
    let start = "while (--sampleFrames >= 0)";
    replace(
        name,
        &mut fixed,
        start,
        1,
        &format!("{FILTER}\n    {start}"),
    )?;
    let offset = unique_offset(name, &fixed, FIRST_FILTER)?;
    fixed.insert_str(
        offset,
        r"
        const double lossL = ampLoss(drySampleL, quietL);
        const double lossR = ampLoss(drySampleR, quietR);
",
    );
    *source = fixed;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::lowpass;

    #[test]
    fn amp_filter_requires_a_matching_history_and_coefficient() {
        let sample = "iirSampleAL = (iirSampleAL * (1.0 - (offsetL * EQ))) + (inputSampleL * (offsetL * EQ));";
        assert_eq!(
            lowpass(sample).as_deref(),
            Some(
                "        iirSampleAL = ampLowpass(iirSampleAL, inputSampleL, (offsetL * EQ), lossL, EQ);"
            )
        );
        assert_eq!(lowpass(&sample.replacen("AL", "AR", 1)), None);
        assert_eq!(lowpass(&sample.replacen("EQ", "BEQ", 1)), None);
    }
}
