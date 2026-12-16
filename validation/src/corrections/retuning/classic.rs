//! Adjust the original biquad delays once at the start of a block.
//! Keep the sample loop, including alternating banks, unmodified.
use super::{SOLVE, check_occurrences, unique_offset};
use std::{fmt::Write as _, io};

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    let banks: &[&str] = match name {
        "BiquadDouble" | "BiquadOneHalf" => &["A", "B"],
        "BiquadTriple" => &["A", "B", "C"],
        _ => &[""],
    };
    let interleaved = name == "BiquadOneHalf";
    let marker = if name == "BiquadStereo" {
        "while (nSampleFrames-- > 0)"
    } else {
        "while (--sampleFrames >= 0)"
    };
    let start = unique_offset(name, source, marker)?;
    let mut setup = String::from(SOLVE);
    let first = if interleaved { "AL" } else { banks[0] };
    writeln!(setup, "const Shape next(type, biquad{first});")
        .expect("writing to a string cannot fail");
    for (downstream, bank) in banks.iter().rev().enumerate() {
        let count = if interleaved { 0 } else { downstream };
        for ch in ['L', 'R'] {
            let (f, slot) = if interleaved {
                (format!("biquad{bank}{ch}"), 7)
            } else {
                (format!("biquad{bank}"), if ch == 'L' { 7 } else { 9 })
            };
            let second = slot + 1;
            let write = format!(
                "{f}[{slot}] = (inputSample{ch} * {f}[3]) - (tempSample{ch} * {f}[5]) + {f}[{second}];"
            );
            check_occurrences(name, &source[start..], &write, 1)?;
            let write =
                format!("{f}[{second}] = (inputSample{ch} * {f}[4]) - (tempSample{ch} * {f}[6]);");
            check_occurrences(name, &source[start..], &write, 1)?;
            writeln!(
                setup,
                "next.move(previous, {f}[{slot}], {f}[{second}], {count});"
            )
            .expect("writing to a string cannot fail");
        }
    }
    setup.push_str("previous = next;\n");
    source.insert_str(start, &setup);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interleaved_filters_have_separate_history_on_both_phases() {
        let mut source = String::from("while (--sampleFrames >= 0) {\n");
        for phase in ['A', 'B'] {
            for ch in ['L', 'R'] {
                let f = format!("biquad{phase}{ch}");
                writeln!(
                    source,
                    "{f}[7] = (inputSample{ch} * {f}[3]) - (tempSample{ch} * {f}[5]) + {f}[8];\n\
                    {f}[8] = (inputSample{ch} * {f}[4]) - (tempSample{ch} * {f}[6]);"
                )
                .unwrap();
            }
        }
        source.push('}');
        let name = "BiquadOneHalf";
        let mut missing = source.replace("biquadBR[8]", "biquadAR[8]");
        assert!(apply(name, &mut missing).is_err());
        apply(name, &mut source).unwrap();
        assert_eq!(source.matches("next.move(previous,").count(), 4);
        assert!(source.contains("next.move(previous, biquadBR[7], biquadBR[8], 0);"));
    }
}
