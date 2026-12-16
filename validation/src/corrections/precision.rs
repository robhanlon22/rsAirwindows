//! Corrections that are local to a single processing method.
use super::{Path, check_occurrences, replace, source_changed, unique_offset};
use std::io;

type Edit = (&'static str, &'static str);

pub(super) fn applies(name: &str) -> bool {
    exclusive(name).is_some()
        || [Path::Single, Path::Double]
            .into_iter()
            .any(|path| !edits(name, path).is_empty())
}

pub(super) fn apply(name: &str, single: &mut String, double: &mut String) -> io::Result<()> {
    if name == "Compresaturator" {
        compressor(single, double)?;
    }
    for (path, source) in [(Path::Single, single), (Path::Double, double)] {
        if let Some((target, markers)) = exclusive(name) {
            for &(old, new) in markers {
                replace(name, source, old, usize::from(path == target), new)?;
            }
        }
        for &(old, new) in edits(name, path) {
            replace(name, source, old, 1, new)?;
        }
    }
    Ok(())
}

// These markers must occur in exactly one of the two methods.
// A separate correction to the same effect may apply to both.
fn exclusive(name: &str) -> Option<(Path, &'static [Edit])> {
    Some(match name {
        "NotJustAnotherDither" => (
            Path::Single,
            &[
                (
                    "noiseShapingL += outputSample - drySampleL;",
                    "noiseShapingL += outputSample - drySampleL; const double quantizedL = outputSample;",
                ),
                (
                    "inputSampleL /= outScale;",
                    "inputSampleL = quantizedL / outScale;",
                ),
                (
                    "inputSampleR /= outScale;",
                    "inputSampleR = outputSample / outScale;",
                ),
            ],
        ),
        "Highpass" | "Lowpass" => (
            Path::Single,
            &[
                ("frexpf((float)inputSampleL", "frexpf((float)outputSampleL"),
                ("frexpf((float)inputSampleR", "frexpf((float)outputSampleR"),
                (
                    "inputSampleL += ((double(fpdL)-uint32_t(0x7fffffff)) * 5.5e-36l",
                    "outputSampleL += ((double(fpdL)-uint32_t(0x7fffffff)) * 5.5e-36l",
                ),
                (
                    "inputSampleR += ((double(fpdR)-uint32_t(0x7fffffff)) * 5.5e-36l",
                    "outputSampleR += ((double(fpdR)-uint32_t(0x7fffffff)) * 5.5e-36l",
                ),
            ],
        ),
        "ZHighpass" => (
            Path::Double,
            &[(
                "inputSampleR -= iirSampleAR;\n\t\t\n\t\tif (inTrim != 1.0) {inputSampleL *= inTrim; inputSampleR *= inTrim;}",
                "inputSampleR -= iirSampleAR;",
            )],
        ),
        _ => return None,
    })
}

fn edits(name: &str, path: Path) -> &'static [Edit] {
    match (name, path) {
        ("PurestGain" | "PurestFade", Path::Single) => &[
            (
                "inputSampleR *= outputgain;",
                "inputSampleR *= outputgain;
              const bool muteL = float(inputSampleL) == 0.;
              const bool muteR = float(inputSampleR) == 0.;",
            ),
            (
                "*out1 = inputSampleL;",
                "*out1 = muteL ? 0. : inputSampleL;",
            ),
            (
                "*out2 = inputSampleR;",
                "*out2 = muteR ? 0. : inputSampleR;",
            ),
        ],
        ("Compresaturator", Path::Single) => &[(
            "int widestRange = C*C*C*5000;",
            "int widestRange = C*C*5000;",
        )],
        ("DubSub", Path::Double) => &[
            (
                "double driveoutput = pow(B,2);",
                "double driveoutput = (B*2.0)-1.0;",
            ),
            (
                "double BassOutGain = pow(F,2) * 0.5;",
                "double BassOutGain = (F*2.0)-1.0;",
            ),
            (
                "double SubOutGain = pow(I,2) * 0.45;",
                "double SubOutGain = (I*2.0)-1.0;",
            ),
        ],
        ("DustBunny", Path::Double) => &[
            ("double inputSampleL;", "float inputSampleL;"),
            ("double inputSampleR;", "float inputSampleR;"),
            ("LataPrevDiffSample) / 0.734", "LataPrevDiffSample) / 2.5"),
            ("RataPrevDiffSample) / 0.734", "RataPrevDiffSample) / 2.5"),
        ],
        ("Lowpass2", Path::Double) => &[("iirAmount += fabs(tight);", "")],
        ("Tape", Path::Single) => &[
            (
                "double drySampleL = inputSampleL;",
                "if (inputgain < 1.0) {
                  inputSampleL *= inputgain;
                  inputSampleR *= inputgain;
              }
              double drySampleL = inputSampleL;",
            ),
            ("if (inputgain != 1.0)", "if (inputgain > 1.0)"),
        ],
        ("VerbTiny", Path::Double) => &[
            ("(BALfreq*X))*0.25;", "(BALfreq*X))*0.5;"),
            ("(BARfreq*X))*0.25;", "(BARfreq*X))*0.5;"),
        ],
        _ => &[],
    }
}

// Keep the stereo detector and mirror update from the double method and
// the single method's output dither. Both controls use the displayed range.
fn compressor(single: &mut String, double: &str) -> io::Result<()> {
    let name = "Compresaturator";
    let start = "double temp = inputSampleL;";
    let end = "if (output < 1.0)";
    let split = |method: &str| {
        let begin = unique_offset(name, method, start)?;
        let end = unique_offset(name, method, end)?;
        if begin >= end {
            return Err(source_changed(name, "compressor markers are out of order"));
        }
        Ok(begin..end)
    };
    let old = split(single)?;
    let stereo = &double[split(double)?];
    check_occurrences(name, &single[old.clone()], "//end pad R", 1)?;
    check_occurrences(name, stereo, "dCount--;", 1)?;
    single.replace_range(old, stereo);
    Ok(())
}
