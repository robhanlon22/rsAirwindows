//! Capture a deterministic Rust render, or compare a new build against it bit for bit.
#![forbid(unsafe_code)]

use airwindows_catalog::select;
use airwindows_dsp::{Descriptor, Effect};
use clap::{Parser, ValueEnum};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use airwindows_validation::{BUFFERED_START_RATE, RATES};

fn block_sizes(rate: u32) -> [usize; 8] {
    let mut sizes = [1, 17, 64, 127, 257, 512, 1024, 2048];
    if rate == BUFFERED_START_RATE {
        sizes.swap(0, 5);
    }
    sizes
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum Mode {
    /// Write a new directory. Existing references are never overwritten.
    Record,
    /// Compare against a previously recorded directory.
    Check,
}

/// Compare two Rust revisions on the same target with the same toolchain.
#[derive(Debug, Parser)]
struct Run {
    mode: Mode,
    directory: PathBuf,
    /// Variable-sized blocks per rate and precision. The first 24 probe the impulse response.
    #[arg(long, default_value_t = 64, value_parser = clap::value_parser!(u32).range(32..))]
    blocks: u32,
    /// Print render time per effect in addition to the overall total.
    #[arg(long)]
    timings: bool,
    /// Restrict this run to exact catalog or plug-in names.
    effects: Vec<String>,
}

fn main() -> io::Result<()> {
    let run = Run::parse();
    let selected: Vec<_> = select(&run.effects)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error.to_string()))?
        .map(|(desc, _)| desc)
        .collect();
    let index = run.directory.join("catalog.txt");
    let names = selected
        .iter()
        .map(|d| d.name)
        .collect::<Vec<_>>()
        .join("\n");
    match run.mode {
        Mode::Record => fs::create_dir(&run.directory)
            .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", run.directory.display())))?,
        Mode::Check => {
            let recorded = fs::read_to_string(&index)
                .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", index.display())))?;
            run.check_catalog(&recorded, &names)?;
        }
    }
    let mut total = Duration::ZERO;
    for desc in &selected {
        let elapsed = run
            .measure(desc)
            .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", desc.name)))?;
        if run.timings {
            println!("{} {:.3} ms", desc.name, elapsed.as_secs_f64() * 1000.0);
        }
        total += elapsed;
    }
    if matches!(run.mode, Mode::Record) {
        // Publish only a complete manifest. Even subset checks rely on this
        // marker because a binary can exist before its reset replay fails.
        let pending = run.directory.join("catalog.tmp");
        fs::write(&pending, names)?;
        fs::rename(pending, index)?;
    }
    println!(
        "{:?} passed for {} effects, {} rates, both precisions, {} blocks plus reset replay. Render time {:.3} s",
        run.mode,
        selected.len(),
        RATES.len(),
        run.blocks,
        total.as_secs_f64()
    );
    Ok(())
}

enum Reference {
    Record(BufWriter<File>),
    Check(BufReader<File>),
}

impl Reference {
    fn compare(&mut self, bytes: &[u8], describe: impl FnOnce(usize) -> String) -> io::Result<()> {
        match self {
            Self::Record(out) => out.write_all(bytes),
            Self::Check(input) => {
                let mut expected = vec![0; bytes.len()];
                input.read_exact(&mut expected)?;
                if let Some(i) = expected.iter().zip(bytes).position(|(a, b)| a != b) {
                    return Err(io::Error::other(format!(
                        "{} differs (expected {:#04x}, got {:#04x})",
                        describe(i),
                        expected[i],
                        bytes[i]
                    )));
                }
                Ok(())
            }
        }
    }

    fn finish(self) -> io::Result<()> {
        match self {
            Self::Record(mut out) => out.flush(),
            Self::Check(mut input) => {
                if input.read(&mut [0])? != 0 {
                    return Err(io::Error::other("trailing reference data"));
                }
                Ok(())
            }
        }
    }
}

impl Run {
    fn check_catalog(&self, recorded: &str, selected: &str) -> io::Result<()> {
        if self.effects.is_empty() {
            // A full comparison also checks order, additions and removals.
            if recorded != selected {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "catalog changed or recording incomplete",
                ));
            }
        } else {
            let mut names = HashSet::new();
            for name in recorded.lines() {
                if name.trim().is_empty() || !names.insert(name) {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("empty or duplicate recorded effect {name:?}"),
                    ));
                }
            }
            if let Some(missing) = selected.lines().find(|name| !names.contains(name)) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("{missing} absent from the recorded catalog"),
                ));
            }
        }
        Ok(())
    }

    fn measure(&self, desc: &Descriptor) -> io::Result<Duration> {
        let path = self.directory.join(format!("{}.bin", desc.name));
        let mut reference = match self.mode {
            Mode::Record => Reference::Record(BufWriter::new(File::create_new(path)?)),
            Mode::Check => Reference::Check(BufReader::new(File::open(path)?)),
        };
        let header = format!(
            "rust-2 {} {} {} {} {} {} {}\n",
            std::env::consts::ARCH,
            std::env::consts::OS,
            cfg!(debug_assertions),
            desc.id,
            desc.mono,
            desc.params.len(),
            self.blocks
        );
        reference.compare(header.as_bytes(), |_| "reference configuration".to_owned())?;
        let mut elapsed = Duration::ZERO;
        for rate in RATES {
            for single in [false, true] {
                let case = Case {
                    desc,
                    rate,
                    single,
                    blocks: self.blocks,
                };
                let mut processor = (desc.create)();
                let (fresh, time) = case.render(&mut *processor)?;
                elapsed += time;
                let precision = if single { "f32" } else { "f64" };
                reference.compare(&fresh, |offset| {
                    format!("{rate} Hz {precision} {}", location(rate, offset))
                })?;
                processor.reset();
                let (replay, _) = case.render(&mut *processor)?;
                if let Some(i) = replay.iter().zip(&fresh).position(|(a, b)| a != b) {
                    return Err(io::Error::other(format!(
                        "{rate} Hz {precision} reset differs from fresh at {}",
                        location(rate, i)
                    )));
                }
            }
        }
        reference.finish()?;
        Ok(elapsed)
    }
}

// Each variable-size block starts with the reported latency, followed by
// the two sample bit patterns for each frame in host order.
fn location(rate: u32, mut offset: usize) -> String {
    let sizes = block_sizes(rate);
    let mut block = 0;
    loop {
        if offset < 4 {
            return format!("block {block} latency");
        }
        offset -= 4;
        let size = sizes[block % sizes.len()] * 16;
        if offset < size {
            let channel = if offset % 16 < 8 { "left" } else { "right" };
            return format!("block {block} frame {} {channel}", offset / 16);
        }
        offset -= size;
        block += 1;
    }
}

struct Case<'a> {
    desc: &'a Descriptor,
    rate: u32,
    single: bool,
    blocks: u32,
}

impl Case<'_> {
    fn render(&self, processor: &mut dyn Effect) -> io::Result<(Vec<u8>, Duration)> {
        let mut output = Vec::new();
        let mut controls: Vec<_> = self.desc.params.iter().map(|p| p.default).collect();
        let rate = f64::from(self.rate);
        let sizes = block_sizes(self.rate);
        if self.rate == BUFFERED_START_RATE {
            // Loaded presets can expose a first-block fade even if a
            // processor's default settings bypass it.
            for (value, preset) in controls
                .iter_mut()
                .zip([0.18, 0.47, 0.34, 0.61, 0.73, 0.88].into_iter().cycle())
            {
                *value = preset;
            }
        }
        let mut seed = 0x25a4_13ef_u32;
        let mut signal = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            f64::from(seed) / f64::from(u32::MAX) - 0.5
        };
        let mut elapsed = Duration::ZERO;
        for block in 0..self.blocks {
            let frames = sizes[block as usize % sizes.len()];
            let mut left = vec![0.; frames];
            let mut right = vec![0.; frames];
            if block == 0 {
                left[0] = 0.25;
                right[0] = -0.125;
            } else if block >= 24 {
                for (i, value) in controls.iter_mut().enumerate() {
                    // Extended runs hold a single control at its endpoint long
                    // enough to force slow pitch heads to cross the write cursor.
                    *value = if (64..512).contains(&block) {
                        if i == 0 {
                            1.0
                        } else {
                            self.desc.params[i].default
                        }
                    } else {
                        match block % 11 {
                            0 => 0.0,
                            1 => 1.0,
                            2 => 0.5,
                            _ => ((block as usize * 37 + i * 13) % 101) as f32 / 100.0,
                        }
                    };
                }
                if block % 9 != 0 {
                    left.fill_with(&mut signal);
                    right.fill_with(&mut signal);
                }
            }
            let latency = self.desc.configured_latency(rate, |i| controls[i]);
            output.extend(latency.to_le_bytes());
            let start = Instant::now();
            if self.single {
                processor.process_f32(rate, &controls, &mut left, &mut right);
            } else {
                processor.process(rate, &controls, &mut left, &mut right);
            }
            elapsed += start.elapsed();
            for (frame, (l, r)) in left.into_iter().zip(right).enumerate() {
                if !l.is_finite() || !r.is_finite() {
                    return Err(io::Error::other(format!(
                        "nonfinite at {} Hz, block {block}, frame {frame}",
                        self.rate
                    )));
                }
                output.extend(l.to_le_bytes());
                output.extend(r.to_le_bytes());
            }
        }
        Ok((output, elapsed))
    }
}

#[cfg(test)]
mod tests {
    use super::{BUFFERED_START_RATE, Case, Run, block_sizes, location};
    use airwindows_catalog::CATALOG;
    use clap::Parser;

    #[test]
    fn mismatch_reports_the_latency_word_or_exact_channel() {
        assert_eq!(location(44_100, 0), "block 0 latency");
        assert_eq!(location(44_100, 4), "block 0 frame 0 left");
        assert_eq!(location(44_100, 19), "block 0 frame 0 right");
        assert_eq!(location(44_100, 20), "block 1 latency");
        assert_eq!(location(44_100, 24 + 16 * 16 + 8), "block 1 frame 16 right");
        assert_eq!(location(44_100, 24 + 17 * 16), "block 2 latency");
        assert_eq!(block_sizes(BUFFERED_START_RATE)[0], 512);
        assert_eq!(location(BUFFERED_START_RATE, 20), "block 0 frame 1 left");
        assert_eq!(
            location(BUFFERED_START_RATE, 4 + 512 * 16),
            "block 1 latency"
        );
    }

    #[test]
    fn a_subset_must_belong_to_the_recorded_catalog() {
        let mut run = Run::try_parse_from(["compare-rust", "check", "unused", "rsSlew4"])
            .expect("valid subset");
        let recording = "PurestGain\nSlew4";
        assert!(run.check_catalog(recording, "Slew4").is_ok());
        assert!(run.check_catalog("", "Slew4").is_err());
        assert!(run.check_catalog("Slew", "Slew4").is_err());
        assert!(run.check_catalog("Retired\nSlew4\n", "Slew4").is_ok());
        for invalid in ["Slew4\nSlew4", "Slew4\n\nRetired", "Retired\n \nSlew4"] {
            assert!(run.check_catalog(invalid, "Slew4").is_err(), "{invalid:?}");
        }
        run.effects.clear();
        assert!(run.check_catalog(recording, "Slew4\nPurestGain").is_err());
    }

    #[test]
    fn schedule_reaches_automation_and_repeats_after_reset() -> std::io::Result<()> {
        assert!(
            Run::try_parse_from(["compare-rust", "record", "unused", "--blocks", "24"]).is_err()
        );
        let desc = CATALOG
            .iter()
            .find(|d| d.name == "SampleUndelay")
            .expect("delay fixture");
        let mut processor = (desc.create)();
        let case = Case {
            desc,
            rate: 132_300,
            single: true,
            blocks: 32,
        };
        let (audio, _) = case.render(&mut *processor)?;
        let frames = 4 * block_sizes(case.rate).iter().sum::<usize>();
        assert_eq!(audio.len(), 32 * 4 + frames * 16);
        assert_eq!(
            &audio[..4],
            &desc.latency_at(f64::from(case.rate)).to_le_bytes()
        );
        processor.reset();
        assert!(case.render(&mut *processor)?.0 == audio);
        Ok(())
    }
}
