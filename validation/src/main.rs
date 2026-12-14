//! Compare Rust processor output with independently rendered C++ reference blocks.
#![forbid(unsafe_code)]

mod profile;

use airwindows_dsp::{Descriptor, CATALOG};
use profile::{path_error, Profile};
use std::fs;
use std::io::{self, Read, Write};
use std::process::ExitCode;

const TOLERANCE: f64 = 1e-7; // -140 dBFS absolute peak error

struct Reference<'a>(&'a [u8]);

impl Reference<'_> {
    fn read<const N: usize>(&mut self) -> io::Result<[u8; N]> {
        let mut value = [0; N];
        self.0.read_exact(&mut value)?;
        Ok(value)
    }

    fn word(&mut self) -> io::Result<u32> {
        Ok(u32::from_le_bytes(self.read()?))
    }

    fn count(&mut self) -> io::Result<usize> {
        usize::try_from(self.word()?).map_err(io::Error::other)
    }

    fn samples(&mut self, frames: usize) -> io::Result<Vec<f64>> {
        (0..frames)
            .map(|_| Ok(f64::from_le_bytes(self.read()?)))
            .collect()
    }
}

/// The AU host renders to float even when the Rust processor uses the double path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RenderMode {
    Single,
    Double,
    AudioUnit,
}

#[derive(Debug, Default)]
struct Stats {
    peak: f64,
    cases: usize,
    frames: usize,
    failed: usize,
}

fn compare(effect: &Descriptor, data: &[u8], mode: RenderMode) -> io::Result<Stats> {
    let mut src = Reference(data);
    let cases = src.count()?;
    let count = src.count()?;
    if count != effect.params.len() || cases == 0 {
        return Err(io::Error::other(format!(
            "unexpected reference header with {cases} cases, {count} parameters, Rust has {}",
            effect.params.len()
        )));
    }
    let mut stats = Stats::default();
    for case in 0..cases {
        let rate = src.word()?;
        let blocks = src.count()?;
        let mut plugin = (effect.create)();
        let mut peak = 0.0_f64;
        let mut offset = 0;
        let mut first = None;
        for block in 0..blocks {
            let frames = src.count()?;
            let params = (0..count)
                .map(|_| Ok(f32::from_le_bytes(src.read()?)))
                .collect::<io::Result<Vec<_>>>()?;
            // Four f64 channels follow each parameter block. Reject a damaged
            // length before using it to size the two scratch buffers.
            if frames > src.0.len() / size_of::<[f64; 4]>() {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    format!(
                        "case {case}, block {block} lacks {frames} stereo input and output frames"
                    ),
                ));
            }
            if case == 0 && block == 0 {
                for (p, value) in effect.params.iter().zip(&params) {
                    if p.default.partial_cmp(value) != Some(std::cmp::Ordering::Equal) {
                        return Err(io::Error::other(format!(
                            "default for {} is {}, expected {value}",
                            p.name, p.default
                        )));
                    }
                }
            }
            let mut left = src.samples(frames)?;
            let mut right = src.samples(frames)?;
            match mode {
                RenderMode::Single => {
                    plugin.process_f32(f64::from(rate), &params, &mut left, &mut right);
                }
                RenderMode::Double | RenderMode::AudioUnit => {
                    plugin.process(f64::from(rate), &params, &mut left, &mut right);
                }
            }
            for (channel, actual) in [("L", left), ("R", right)] {
                for (index, sample) in actual.into_iter().enumerate() {
                    let expected = f64::from_le_bytes(src.read()?);
                    // Reproduce the host output format for f32 and AU-only kernels.
                    let sample = if mode == RenderMode::Double {
                        sample
                    } else {
                        f64::from(sample as f32)
                    };
                    let error = if !sample.is_finite() || !expected.is_finite() {
                        f64::INFINITY
                    } else {
                        (sample - expected).abs()
                    };
                    peak = peak.max(error);
                    if error > TOLERANCE && first.is_none() {
                        first = Some((channel, offset + index, expected, sample));
                    }
                }
            }
            offset += frames;
        }
        if offset == 0 {
            return Err(io::Error::other("empty reference"));
        }
        if let Some((ch, frame, expected, actual)) = first {
            eprintln!(
                "{} {rate} Hz peak error {peak:.4e}, first difference {ch}[{frame}] expected {expected:.8e} got {actual:.8e}",
                effect.name
            );
            stats.failed += 1;
        }
        stats.peak = stats.peak.max(peak);
        stats.frames += offset;
        stats.cases += 1;
    }
    if !src.0.is_empty() {
        return Err(io::Error::other("unexpected trailing reference data"));
    }
    Ok(stats)
}

fn main() -> io::Result<ExitCode> {
    let (profile, args) = Profile::parse(std::env::args_os().skip(1));
    let mut names = args
        .into_iter()
        .map(|arg| {
            arg.into_string().map_err(|name| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("invalid effect name {}", name.display()),
                )
            })
        })
        .collect::<io::Result<Vec<_>>>()?;
    let dir = profile.dir();
    if !dir.exists() {
        return Err(io::Error::other(format!(
            "{} missing. Run make-reference with the same flags first.",
            dir.display()
        )));
    }
    let lock = profile.lock_file()?;
    lock.lock_shared()?;
    let read_manifest = |file: &str| {
        let path = dir.join(file);
        fs::read_to_string(&path).map_err(path_error(&path))
    };
    let manifest = read_manifest("effects.txt")?;
    if manifest.is_empty() {
        return Err(io::Error::other("reference generation incomplete"));
    }
    let float_effects = read_manifest("float-effects.txt")?;
    if names.is_empty() {
        names.extend(manifest.lines().map(str::to_owned));
        if !profile.single && names.len() != CATALOG.len() {
            return Err(io::Error::other("reference and Rust catalog sizes differ"));
        }
    }
    if let Some(name) = names.iter().find(|n| !manifest.lines().any(|s| s == *n)) {
        return Err(io::Error::other(format!(
            "{name} absent from {}",
            dir.display()
        )));
    }
    let mut failed = 0;
    let mut exact = 0;
    let mut total = Stats::default();
    for name in &names {
        let Some(effect) = CATALOG.iter().find(|d| d.name == name) else {
            eprintln!("{name} missing from Rust catalog");
            failed += 1;
            continue;
        };
        let path = dir.join(format!("{name}.bin"));
        let data = fs::read(&path).map_err(path_error(&path))?;
        let mode = if profile.single {
            RenderMode::Single
        } else if float_effects.lines().any(|s| s == name) {
            RenderMode::AudioUnit
        } else {
            RenderMode::Double
        };
        // Isolate each processor so one panic still leaves a full failure report.
        match std::panic::catch_unwind(|| compare(effect, &data, mode)) {
            Ok(Ok(stats)) => {
                total.cases += stats.cases;
                total.frames += stats.frames;
                total.failed += stats.failed;
                if stats.failed > 0 {
                    failed += 1;
                } else {
                    total.peak = total.peak.max(stats.peak);
                    exact += usize::from(stats.peak == 0.0);
                }
            }
            Ok(Err(err)) => {
                eprintln!("{name} could not compare, {err}");
                failed += 1;
            }
            Err(_) => {
                eprintln!("{name} panicked");
                failed += 1;
            }
        }
    }
    let passed = names.len() - failed;
    writeln!(io::stdout().lock(),
        "{passed}/{} effects within {TOLERANCE:e}, {exact} exact. Peak error among passes {:.4e}. {} of {} rendered cases differed, {} stereo frames compared.",
        names.len(), total.peak, total.failed, total.cases, total.frames
    )?;
    Ok(if failed == 0 && passed > 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

#[cfg(test)]
mod tests {
    use super::{compare, Descriptor, RenderMode, CATALOG};
    use std::io;

    // One one-frame block in the host's binary format.
    fn fixture(right_output: f64) -> Vec<u8> {
        let mut bytes = Vec::new();
        for n in [1_u32, 0, 44_100, 1, 1] {
            bytes.extend(n.to_le_bytes());
        }
        for sample in [0.25, -0.5, 0.25, right_output] {
            bytes.extend(sample.to_le_bytes());
        }
        bytes
    }

    fn mono() -> &'static Descriptor {
        CATALOG
            .iter()
            .find(|d| d.name == "LeftoMono")
            .expect("the test fixture requires LeftoMono")
    }

    #[test]
    fn compares_both_channels_at_both_precisions() {
        for mode in [
            RenderMode::Single,
            RenderMode::Double,
            RenderMode::AudioUnit,
        ] {
            let passing = compare(mono(), &fixture(0.25), mode)
                .expect("the fixture contains a complete stereo block");
            assert_eq!((passing.frames, passing.failed, passing.peak), (1, 0, 0.0));
            for bad_sample in [-0.5, f64::INFINITY, f64::NAN] {
                let failing = compare(mono(), &fixture(bad_sample), mode).expect(
                    "an incorrect sample should count as a difference, not a malformed block",
                );
                assert_eq!(failing.failed, 1);
            }
        }
    }

    #[test]
    fn requires_a_complete_fixture_with_the_expected_parameter_count() {
        let mut data = fixture(0.25);
        assert!(compare(mono(), &data[..data.len() - 1], RenderMode::Double).is_err());
        let with_params = CATALOG
            .iter()
            .find(|d| !d.params.is_empty())
            .expect("the catalog contains a parameterized effect");
        assert!(compare(with_params, &data, RenderMode::Double).is_err());
        let mut truncated = data.clone();
        truncated[16..20].copy_from_slice(&u32::MAX.to_le_bytes());
        let error = compare(mono(), &truncated, RenderMode::Double)
            .expect_err("an impossible frame count must fail before allocating");
        assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
        data.push(0);
        assert!(compare(mono(), &data, RenderMode::Double).is_err());
    }
}
