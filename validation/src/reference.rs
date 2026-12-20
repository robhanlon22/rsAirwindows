//! Build the original C++ processors in isolated, test-only host processes.
#![forbid(unsafe_code)]

mod continuous;
mod corrections;

use corrections::{
    apply_corrections, check_occurrences, clamp_digits, correct_au, header_edit, needs_correction,
};

use airwindows_validation::{BUFFERED_START_RATE, Profile, RATES, path_error};
use clap::Parser;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;

/// Compile and run the original C++ processors to generate reference audio.
#[derive(Debug, Parser)]
#[command(name = "make-reference")]
struct MakeReference {
    #[command(flatten)]
    profile: Profile,
    /// Path to a trusted Airwindows checkout.
    #[arg(value_name = "CHECKOUT")]
    root: PathBuf,
}

fn block_sizes(rate: u32, tail_blocks: usize) -> Vec<u32> {
    let mut blocks = vec![1_u32, 7, 32, 173, 512, 257, 409, 1024, 2048];
    blocks.extend(std::iter::repeat_n(2048, tail_blocks));
    if rate == BUFFERED_START_RATE {
        blocks.swap(0, 4);
    }
    blocks
}

// In these rooms the predelay length changes along with the tank
// rate. Leave the 96 kHz automation intact. The plates already
// have a separate length test at 48 kHz.
fn slow_tank(prefix: &str, rate: u32) -> Option<u16> {
    match (prefix, rate) {
        ("hall", 48_000) | ("modplate", 132_300) => Some(2),
        ("beyond" | "reflections", 48_000) => Some(1),
        _ => None,
    }
}

// Append fixed stimuli after the standard signal. These holds can run
// longer than the 32-block automation cycle used by the other tests.
#[derive(Clone, Copy, Debug)]
struct AmpBlock {
    frames: u32,
    controls: [f32; 4],
    level: f64,
}

fn amp_blocks(prefix: &str, rate: u32) -> Vec<AmpBlock> {
    let mut blocks = Vec::new();
    let mut hold = |count, frames, controls, level| {
        blocks.extend(std::iter::repeat_n(
            AmpBlock {
                frames,
                controls,
                level,
            },
            count,
        ));
    };
    match (rate, prefix) {
        (_, "monitor" | "ditherbox") => {
            // Sweep every listening position, including the extremes
            // that the ordinary parameter cycle never reaches. Reverse
            // through a partial fade and let all four delays fill.
            let last = if prefix == "monitor" { 16u16 } else { 24 };
            let fade = rate.div_ceil(500);
            for i in 0..=last {
                let setting = |j| [f32::from(j) / f32::from(last), 0., 0., 0.];
                hold(1, fade / 3, setting(i), 0.125);
                hold(1, 1, setting(i.saturating_sub(1)), 0.125);
                hold(1, fade, setting(i), -0.0625);
                hold(1, 1, setting(i), 0.1875);
                hold(1, 1601, setting(i), 0.);
            }
        }
        (48_000, "skew_amp" | "valve_amp" | "grind_amp") => {
            hold(1, 132, [0.; 4], 256.);
            hold(1, 1024, [0., 0., 1., 1.], 0.);
        }
        (192_000, "skew_amp") => {
            let dark = [1., 0.00004, 1., 1.];
            hold(1, 1, dark, 256.);
            hold(16, 2048, dark, 0.);
            hold(1, 1024, [1.; 4], 0.);
        }
        (192_000, "valve_amp" | "grind_amp" | "crick_bass") => {
            hold(1, 1, [0.5, 0.5, 0.8, 1.], 1e12);
            hold(4, 2048, [0.5, 0.5, 0.8, 1.], 0.);
        }
        (132_300, "skew_amp" | "valve_amp") => {
            let slow = if prefix == "valve_amp" {
                [0.003, 0.75, 1., 1.]
            } else {
                [0.75, 0.00035, 1., 1.]
            };
            hold(4, 2048, slow, 0.5);
            hold(16, 2048, slow, 1e-20);
            hold(1, 1024, [1.; 4], 1e-20);
        }
        (96_000, "skew_amp" | "valve_amp") => {
            let quiet = [0.75, 0.75, 0.002, 1.];
            hold(4, 2048, quiet, 0.5);
            hold(16, 2048, quiet, 0.);
            hold(1, 1024, [0.75, 0.75, 1., 1.], 0.);
        }
        _ => {}
    }
    blocks
}

fn parameter_value(prefix: &str, rate: u32, block: u16, p: u16, fixed: &[f32]) -> f32 {
    match rate {
        88_200 if prefix == "room" => {
            let mode = match block {
                1 => 0.,
                0 | 2..=17 => 0.6,
                _ => 1.,
            };
            [mode, 0., 0., 1.][usize::from(p.min(3))]
        }
        48_000 if prefix == "alternating" => {
            let settings = if block == 1 {
                [0.625, 0.5, 1., 1.]
            } else {
                [0., 0.75, 0.75, 1.]
            };
            settings[usize::from(p.min(3))]
        }
        48_000 if matches!(prefix, "shelves" | "quadratic") => {
            let treble = u16::from(prefix == "quadratic");
            if p == treble && block == 1 { 0. } else { 0.5 }
        }
        48_000 if matches!(prefix, "xregion" | "zregion" | "zregion2") => {
            let input = if prefix == "xregion" { 0.5 } else { 0.1 };
            let [last, depth] = if block == 1 { [0.75, 0.] } else { [0.25, 1.] };
            [input, 0.5, last, depth, 1.][usize::from(p.min(4))]
        }
        48_000 if prefix == "cathedral" => 1.,
        48_000 if prefix == "strip" => {
            [1., 0.5, 0.5, 1., 0.4, 0.4, 0., 1., 0., 0., 0., 0.5][usize::from(p.min(11))]
        }
        48_000 if prefix == "dynamics" => f32::from(p != 2),
        88_200 if prefix == "dynamics" => [0., 0.5, 0.5, 1.][usize::from(p.min(3))],
        88_200 if prefix == "strip" => {
            [0.5, 0.5, 0.5, 1., 0.4, 0.4, 0., 0.59460354, 0., 0., 0., 0.5][usize::from(p.min(11))]
        }
        88_200 if prefix == "guitar" => {
            [0.35, 0.5, 0.5, 0.5, 0.5, 0.5, 0.9, 0.1, 0.5, 0.7][usize::from(p.min(9))]
        }
        48_000 if prefix == "logical" => [0.2, 0.4, 0.2, 0.5, 1.][usize::from(p.min(4))],
        48_000 if prefix == "smooth" => f32::from(p != 0 || block < 7),
        48_000 if prefix == "balance" => [0.75, 0.25, 0.875, 0., 1.][usize::from(p.min(4))],
        48_000 if prefix == "bass" => match p {
            1 if block.is_multiple_of(2) => 0.5,
            1 => 0.49,
            _ => 1.,
        },
        96_000 if prefix == "headroom" => match p {
            1 if block == 0 => 0.95,
            3 => 0.,
            4 | 5 => 0.5,
            _ => 1.,
        },
        // Switch from Notch to Bandpass after the right-channel impulse.
        48_000 if prefix == "type" => match p {
            0 if block == 8 => 0.625,
            1 => 0.,
            _ => 1.,
        },
        // Put an impulse near the end of the predelay. Open the
        // room after more than two spans at the shortest setting.
        48_000 if prefix == "space" => match p {
            0 => f32::from(!(2..12).contains(&block)),
            1 => 0.,
            2 | 4 => 0.5,
            _ => 1.,
        },
        48_000 if prefix == "infinity" => [1., 0., 0., 1.][usize::from(p.min(3))],
        48_000 if prefix == "infinity2" => [1., 0., 0., 0., 1., 1.][usize::from(p.min(5))],
        48_000 if prefix == "shorten" => match p {
            0 => 0.,
            1 => {
                if block < 2 || !block.is_multiple_of(2) {
                    0.185
                } else {
                    0.
                }
            }
            2 => f32::from(block != 0),
            _ => 1.,
        },
        48_000 if prefix == "headroom" => match p {
            0 if block < 4 => 1e-8,
            0 | 2 => 1.,
            _ => 0.5,
        },
        48_000 if prefix == "servo" => 1.,
        48_000 if prefix == "beam" => [0., 0.5, 0.75][usize::from(p.min(2))],
        48_000 if prefix == "dark" => {
            if p == 0 {
                0.
            } else {
                0.75
            }
        }
        48_000 if prefix == "channel" => f32::from(p == 2 && block < 8),
        48_000 if prefix == "echojam" => f32::from(p > 0),
        48_000 if prefix == "cluster" => match p {
            0 => 0.006,
            1 => 0.326,
            _ => 1.,
        },
        48_000 if prefix == "sustain" => match p {
            0 => 0.,
            1 => 0.5,
            _ => 1.,
        },
        44_100 => -1.0, // Tell the reference host to keep constructor defaults.
        // Select the near-dry resonance before the input stops.
        // Keep it there across the quiet hold.
        96_000 if prefix == "aura" && block >= 8 => {
            if p == 0 {
                1.
            } else {
                0.075
            }
        }
        // At unity feedback, test whether silence alone can
        // charge the shortest grain.
        192_000 if prefix == "grain" => f32::from(p > 1),
        // Write part of a long grain, leave its outer slots
        // untouched for 3,738 frames, then reopen in silence.
        96_000 if prefix == "grain" => match p {
            2 => f32::from((5..9).contains(&block)),
            3 => 0.,
            _ => 1.,
        },
        // Disable compression during the tone and re-enable
        // the detector at a low setting before the low-level probe.
        96_000 if prefix == "overheads" && p == 0 => match block {
            0..5 => 1.,
            5 | 6 => 0.,
            _ => 0.02,
        },
        // Short delay times let the echo reach playback while
        // the filter is still moving. Time is a tape speed.
        96_000 if prefix == "repeats" && p == 0 => 1.0,
        96_000 => 0.18 + f32::from((p * 29 + block * 7) % 32) * 0.02,
        _ => fixed
            .get(usize::from(p))
            .copied()
            .unwrap_or_else(|| 0.13 + f32::from((p * 17 + 5) % 31) * 0.024),
    }
}

fn input_sample(prefix: &str, rate: u32, block: u16, i: u32, channel: u32) -> f64 {
    let t = f64::from(i) / f64::from(rate);
    let phase = std::f64::consts::TAU * t;
    match (i, channel) {
        _ if rate == 88_200 && prefix == "room" => match (i, channel) {
            (0, 0) => 0.5,
            (0, 1) => -0.25,
            _ => 0.,
        },
        _ if rate == 48_000 && matches!(prefix, "xregion" | "zregion" | "zregion2") => {
            let x = if i < 128 {
                0.125 * (phase * 1000.).cos()
            } else {
                1e-20
            };
            if channel == 0 { x } else { -x }
        }
        _ if rate == 48_000 && matches!(prefix, "alternating" | "shelves" | "quadratic") => {
            let x = match i {
                0 => 0.125,
                1 => 0.25,
                _ => 1e-20,
            };
            if channel == 0 { x } else { -x }
        }
        _ if prefix == "strip" && rate == 48_000 => {
            if channel == 0 {
                0.125
            } else {
                -0.125
            }
        }
        _ if prefix == "dynamics" && rate == 48_000 => {
            let x = match i {
                0..65_536 if i % 1024 == 1023 => -0.0002,
                0..65_536 => 0.75,
                131_072.. => return 0.005,
                _ => 0.,
            };
            if channel == 0 { x } else { -x }
        }
        _ if matches!(prefix, "dynamics" | "guitar" | "strip") && rate == 88_200 => {
            // The first 80 samples sit between the gate thresholds
            // except for a one-sample dip at index 1.
            let x = match i {
                1 => 0.04,
                0..80 => 0.044,
                80 => -0.044,
                _ => -0.02,
            };
            if channel == 0 { x } else { -x }
        }
        _ if prefix == "logical" && rate == 48_000 => match i {
            0..4096 => -0.75,
            69_632 | 69_633 => 0.01,
            _ => 0.,
        },
        _ if prefix == "smooth" && rate == 48_000 => {
            if block >= 7 {
                0.125
            } else if i.is_multiple_of(2) {
                0.03125
            } else {
                -0.03125
            }
        }
        _ if prefix == "balance" && rate == 48_000 => f64::from(i == 4462) * 0.125,
        _ if prefix == "bass" && rate == 48_000 => {
            if block == 0 {
                0.125 * (80. * (phase + std::f64::consts::TAU / f64::from(rate))).sin()
            } else {
                f64::from(channel == 1) * 0.125
            }
        }
        _ if prefix == "curve" && rate == 48_000 => match i {
            0 => 4.,
            2053 if channel == 0 => 0.6,
            _ => 0.03125,
        },
        _ if prefix == "cathedral" && rate == 48_000 => match i {
            0 => 128.,
            1..=8192 => 0.,
            _ => 0.0625 * (phase * 997.).sin(),
        },
        _ if prefix == "headroom" && rate == 96_000 => {
            f64::from(i == 71_681 && channel == 0) * 0.25
        }
        _ if prefix == "type" && rate == 48_000 => f64::from(i == 2414 && channel == 1) * 0.125,
        _ if prefix == "space" && rate == 48_000 => f64::from(i == 2 && channel == 0),
        // The first impulse must expire. The second tests the
        // reopened wet path.
        _ if slow_tank(prefix, rate).is_some() => {
            f64::from(matches!(i, 4096 | 135_193) && channel == 0) * 0.125
        }
        _ if matches!(prefix, "plate" | "modplate") && rate == 48_000 => {
            f64::from(i == 0 && channel == 0)
        }
        // Two overloads reach the delay bank and the dry feedback control.
        _ if rate == 48_000 && matches!(prefix, "infinity" | "infinity2") => match (i, channel) {
            (0, 0) | (129, 1) => 8.,
            (0, 1) | (129, 0) => -8.,
            _ => 0.,
        },
        _ if prefix == "grain" && rate == 192_000 => 0.0,
        // An alternating signal excites the slowest mode.
        (0..3200, _) if prefix == "aura" && rate == 96_000 && block >= 8 => {
            if (i + channel).is_multiple_of(2) {
                0.25
            } else {
                -0.25
            }
        }
        _ if rate == 48_000 && matches!(prefix, "cluster" | "sustain" | "headroom") => 0.,
        _ if rate == 48_000 && prefix == "shorten" => {
            if i == 0 && channel == 0 {
                1e-6
            } else {
                0.
            }
        }
        _ if rate == 48_000 && prefix == "servo" => match (i, channel) {
            (0..=3199, 0) => 4.,
            (0..=3199, _) => -4.,
            _ => 0.,
        },
        _ if rate == 48_000 && matches!(prefix, "dark" | "beam") => {
            if (i, channel) == (0, 0) {
                0.125
            } else {
                0.
            }
        }
        _ if rate == 48_000 && prefix == "channel" => {
            if (i / 2 + channel).is_multiple_of(2) {
                1.
            } else {
                -1.
            }
        }
        _ if rate == 48_000 && prefix == "echojam" => 0.,
        (0, 0) => 1.13,
        (3, 1) => -0.87,
        // One release frame follows the 2,048 quiet
        // frames, then a bipolar stereo probe in the same block.
        (3200..=5248, _) if prefix == "overheads" && rate == 96_000 => {
            if channel == 0 {
                2.0f64.powi(-24)
            } else {
                0.0
            }
        }
        (5249, _) if prefix == "overheads" && rate == 96_000 => {
            if channel == 0 {
                0.0125
            } else {
                -0.0125
            }
        }
        (0..=7 | 3200.., _) => 0.0,
        (_, 0) => 0.69 * (phase * 997.).sin() + 0.1 * (phase * 11023.).cos(),
        _ => 0.49 * (phase * 137.).cos() - 0.2 * (phase * 7843.).sin(),
    }
}

fn write_signals(path: &Path, prefix: &str, tail_blocks: usize, fixed: &[f32]) -> io::Result<()> {
    let rates = u32::try_from(RATES.len()).map_err(io::Error::other)?;
    for (case, rate) in RATES.into_iter().enumerate() {
        // Send an impulse at minimum predelay, wait beyond two complete
        // storage spans and open the line for another 36,864 frames.
        let plate = matches!(prefix, "plate" | "modplate") && rate == 48_000;
        let derez = slow_tank(prefix, rate);
        let extra = amp_blocks(prefix, rate);
        let blocks = if plate {
            let mut blocks = vec![1];
            blocks.extend(std::iter::repeat_n(2048, 64 + 18));
            blocks
        } else if derez.is_some() {
            // First move an impulse beyond the shortened delay, then slow
            // the clock for four windows and reopen for one full lap.
            let mut blocks = vec![2048, 2048, 24, 1];
            blocks.extend(std::iter::repeat_n(2048, 64));
            blocks.push(1);
            blocks.extend(std::iter::repeat_n(2048, 32));
            blocks
        } else if prefix == "room" && rate == 88_200 {
            // Load Z in Room. Two Chamber samples shift the impulse
            // into its oldest tap. Return to Room before Zarathu.
            let mut blocks = vec![1, 2];
            blocks.extend(std::iter::repeat_n(2048, 16 + 6));
            blocks
        } else if rate == 48_000 && matches!(prefix, "alternating" | "shelves" | "quadratic") {
            // Move just one phase to a different setting, then visit
            // both in the same block. Keep the ordinary render length.
            let mut blocks = block_sizes(rate, 0);
            blocks.splice(0..2, [1, 1, 6]);
            blocks
        } else if rate == 48_000 && matches!(prefix, "xregion" | "zregion" | "zregion2") {
            // Move Last for one frame with only the first band active.
            let mut blocks = block_sizes(rate, 0);
            // ZRegion2 ramps per block. Return in a one-frame
            // block so its ramp has reached the original setting.
            if prefix == "zregion2" {
                blocks.splice(0..4, [128, 1, 1, 83]);
            } else {
                blocks.splice(0..4, [128, 1, 84]);
            }
            blocks
        } else if prefix == "cathedral" && rate == 48_000 {
            // Start a 997 Hz sine while the impulse response is still decaying.
            let mut blocks = vec![1];
            blocks.extend(std::iter::repeat_n(2048, 4 + 12));
            blocks
        } else if prefix == "dynamics" && rate == 48_000 {
            // Sparse sign changes load one gain. Exercise both
            // alternating lanes after 65,536 zero samples.
            let mut blocks = vec![2048; 64];
            blocks.push(4);
            blocks
        } else if prefix == "logical" && rate == 48_000 {
            // Charge one sign, let go, then test both alternating lanes.
            let mut blocks = vec![2048; 34];
            blocks.push(2);
            blocks
        } else if prefix == "bass" && rate == 48_000 {
            // Enable one more filter stage for a frame between blocks with zero left input.
            vec![256, 1024, 1, 1024, 1, 1024, 1, 1132]
        } else if prefix == "headroom" && rate == 96_000 {
            // Let ADT settle on its last tap before the impulse.
            let mut blocks = vec![1];
            blocks.extend(std::iter::repeat_n(2048, 35 + 6));
            blocks
        } else {
            block_sizes(rate, tail_blocks)
        };
        let block_count = u32::try_from(blocks.len() + extra.len()).map_err(io::Error::other)?;
        let signal = path.join(format!("{prefix}_{case}.dat"));
        let file = File::create(&signal).map_err(path_error(&signal))?;
        let mut writer = BufWriter::new(file);
        writer.write_all(&rates.to_le_bytes())?;
        writer.write_all(&rate.to_le_bytes())?;
        writer.write_all(&block_count.to_le_bytes())?;
        let mut sample = 0;
        // The automated parameter sequence repeats every 32 blocks.
        for (block, &frames) in (0_u16..32).cycle().zip(&blocks) {
            writer.write_all(&frames.to_le_bytes())?;
            for p in 0_u16..64 {
                let value = if let Some(resolution) = derez {
                    match p {
                        // Use the minimum tank step without making upstream
                        // convert the reciprocal of zero to an integer.
                        _ if p == resolution => {
                            if (4_120..135_193).contains(&sample) {
                                0.0001
                            } else {
                                1.
                            }
                        }
                        0 => f32::from(prefix == "modplate"),
                        1 => 0.,
                        _ => 1.,
                    }
                } else if plate {
                    match p {
                        1 => 0.,
                        3 => f32::from(sample > 128 * 1024),
                        _ => 1.,
                    }
                } else {
                    parameter_value(prefix, rate, block, p, fixed)
                };
                writer.write_all(&value.to_le_bytes())?;
            }
            for channel in [0, 1] {
                for i in sample..sample + frames {
                    let x = input_sample(prefix, rate, block, i, channel);
                    writer.write_all(&x.to_le_bytes())?;
                }
            }
            sample += frames;
        }
        for AmpBlock {
            frames,
            controls,
            level,
        } in extra
        {
            writer.write_all(&frames.to_le_bytes())?;
            let mut params = [0_f32; 64];
            params[..4].copy_from_slice(&controls);
            for value in params {
                writer.write_all(&value.to_le_bytes())?;
            }
            let right = if prefix == "monitor" {
                level * 0.5
            } else {
                -level
            };
            for channel in [level, right] {
                for _ in 0..frames {
                    writer.write_all(&channel.to_le_bytes())?;
                }
            }
        }
        writer.flush()?;
    }
    Ok(())
}

// Inline only the headers that need extra state in the comparison host.
// AU copyright comments sometimes use a legacy encoding.
fn corrected_header(src: &Path, name: &str, profile: Profile) -> io::Result<Option<String>> {
    let Some((marker, replacement)) = header_edit(name, profile) else {
        return Ok(None);
    };
    let path = src.join(name).join(format!("{name}.h"));
    let bytes = fs::read(&path).map_err(path_error(&path))?;
    let header = String::from_utf8_lossy(&bytes);
    check_occurrences(name, &header, marker, 1)?;
    Ok(Some(header.replacen(marker, replacement, 1)))
}

// Apple Silicon evaluates long double as binary64. On x86 the extra bits
// change the final Mastering quantizer decision. Match the original type
// locally without changing the platform math library's calling convention.
fn mastering_precision(name: &str, source: &mut String) -> io::Result<()> {
    let count = match name {
        "Mastering" => 40,
        "MasteringMono" => 14,
        _ => return Ok(()),
    };
    check_occurrences(name, source, "long double ", count)?;
    *source = source.replace("long double ", "double ");
    Ok(())
}

// The corrected host renders two complete C++ responses during a
// menu transition, including their independent histories.
fn filter_adapter(name: &str, ty: String, count: &str, profile: Profile) -> String {
    if profile.upstream {
        return ty;
    }
    let modes = match name {
        "Biquad" | "BiquadDouble" | "BiquadTriple" | "BiquadOneHalf" | "BiquadStereo"
        | "Biquad2" => 4,
        "BiquadNonLin" => 2,
        "Channel4" | "Channel5" | "Channel6" | "Channel7" | "Channel8" => 3,
        "Channel9" | "ChannelX" | "UltrasonX" => 5,
        "HypersonX" => 7,
        _ => return ty,
    };
    format!("FilterMenu<{ty}, ref_{name}::{count}, {modes}>")
}

fn write_au(
    code: &mut impl Write,
    calls: &mut impl Write,
    src: &Path,
    name: &str,
    profile: Profile,
) -> io::Result<()> {
    let corrected = needs_correction(name, profile);
    // These AU sources declare Float32 only for sample pointers.
    // Round at the host boundary, not between two conversion filters.
    let wide = corrected
        && matches!(
            name,
            "ConsoleRMono"
                | "ConsoleX3Mono"
                | "OrbitKickMono"
                | "ToTape7Mono"
                | "ToTape8Mono"
                | "ToTape9Mono"
        );
    if wide {
        writeln!(code, "using Float32 = double;")?;
    }
    if corrected || name == "MasteringMono" {
        // Some AU sources use a legacy encoding in copyright comments.
        let path = src.join(name).join(format!("{name}.cpp"));
        let bytes = fs::read(&path).map_err(path_error(&path))?;
        let include = match corrected_header(src, name, profile)? {
            Some(header) => header.replace(
                &format!("#include \"{name}Version.h\""),
                &format!("#include \"{name}/{name}Version.h\""),
            ),
            None => format!("#include \"{name}/{name}.h\""),
        };
        let marker = format!("#include \"{name}.h\"");
        let source = String::from_utf8_lossy(&bytes);
        check_occurrences(name, &source, &marker, 1)?;
        let mut source = source.replacen(&marker, &include, 1);
        mastering_precision(name, &mut source)?;
        if corrected {
            correct_au(name, &mut source)?;
        }
        writeln!(code, "{source}")?;
    } else {
        writeln!(code, "#include \"{name}/{name}.cpp\"")?;
    }
    writeln!(code, "}}")?;
    let ty = format!("ref_{name}::{name}");
    let adapter = if matches!(name, "BiquadStereo" | "Gatelinked") {
        format!("Stereo<{ty}>")
    } else {
        let sample = if wide { "double" } else { "float" };
        format!("DualMono<{ty}, {ty}::{name}Kernel, {sample}>")
    };
    let adapter = filter_adapter(name, adapter, "kNumberOfParameters", profile);
    let signal = match name {
        "curvemono" => "curve",
        "DynamicsMono" => "dynamics",
        _ => "signals",
    };
    writeln!(
        calls,
        "render<{adapter}, ref_{name}::kNumberOfParameters>(\"{name}\", \"{signal}\", {}, {}ULL);",
        profile.upstream,
        continuous::control_mask(name)
    )
}

fn write_vst(
    code: &mut impl Write,
    calls: &mut impl Write,
    src: &Path,
    name: &str,
    profile: Profile,
) -> io::Result<()> {
    if let Some(header) = corrected_header(src, name, profile)? {
        writeln!(code, "{header}")?;
    }
    writeln!(code, "#include \"{name}/{name}.cpp\"")?;
    // Clang's UB sanitizer catches conversion of very large negative
    // doubles to int in these dithers, before the digit range check.
    let clamp_digit = matches!(
        name,
        "Ditherbox" | "NotJustAnotherCD" | "StudioTan" | "Righteous4"
    );
    let corrected = needs_correction(name, profile);
    if clamp_digit || corrected || name == "Mastering" {
        let path = src.join(name).join(format!("{name}Proc.cpp"));
        let mut source = fs::read_to_string(&path).map_err(path_error(&path))?;
        mastering_precision(name, &mut source)?;
        if clamp_digit {
            clamp_digits(name, &mut source)?;
        }
        if corrected {
            apply_corrections(name, &mut source)?;
        }
        writeln!(code, "{source}")?;
    } else {
        writeln!(code, "#include \"{name}/{name}Proc.cpp\"")?;
    }
    code.write_all(
        b"}\n#undef __Gain_H\n#undef THREEBYTHREE\n#undef FOURBYFOUR\n#undef SIXBYSIX\n",
    )?;
    let signal = match name {
        "kAlienSpaceship" | "kStation" | "kCathedral5" | "VerbSixes" => "tail",
        "NonlinearSpace" => "space",
        "Monitoring" | "Monitoring2" | "Monitoring3" => "monitor",
        "Ditherbox" => "ditherbox",
        "XRegion" => "xregion",
        "ZRegion" => "zregion",
        "ZRegion2" => "zregion2",
        "Biquad2" => "type",
        "BiquadOneHalf" => "alternating",
        "Baxandall" | "Baxandall2" => "shelves",
        "Baxandall3" | "DubPlate2" => "quadratic",
        "curve" | "Recurve" => "curve",
        "kCathedral" => "cathedral",
        "Logical4" => "logical",
        "Dynamics" => "dynamics",
        "CStrip" => "strip",
        "PointyGuitar" | "PunchyGuitar" => "guitar",
        "BigAmp" | "MidAmp" | "LilAmp" => "skew_amp",
        "FireAmp" | "LeadAmp" => "valve_amp",
        "GrindAmp" => "grind_amp",
        "CrickBass" => "crick_bass",
        "Smooth" => "smooth",
        "Preponderant" => "balance",
        "SubTight" => "bass",
        "SoftClock" | "SoftClock2" | "SoftClock3" => "clock",
        "BrightAmbience3" => "cluster",
        "kPlateA" | "kPlateB" | "kPlateC" | "kPlateD" => "plate",
        "kPlate140" | "kPlate240" => "modplate",
        "kCathedral4" | "kCosmos" => "reflections",
        "kBeyond" => "beyond",
        "CreamCoat" | "kCathedral3" | "kGuitarHall" => "hall",
        "Infinity" => "infinity",
        "Infinity2" => "infinity2",
        "Echojam" => "echojam",
        "Channel5" => "channel",
        "Beam" => "beam",
        "Dark" => "dark",
        "BrightAmbience2" => "shorten",
        "ADT" => "headroom",
        "Console5Channel" | "Console5Buss" | "Console5DarkCh" => "servo",
        "MV" | "MV2" => "sustain",
        "PitchDelay" | "TapeDelay2" => "repeats",
        "Aura" => "aura",
        "PitchNasty" => "grain",
        "Overheads" => "overheads",
        "GlitchShifter" | "TripleSpread" => "shift",
        "AverMatrix" => "inverted",
        "Ultralight3" => "bypass",
        "PocketVerbs" => "room",
        _ => "signals",
    };
    let adapter = filter_adapter(
        name,
        format!("ref_{name}::{name}"),
        "kNumParameters",
        profile,
    );
    writeln!(
        calls,
        "render<{adapter}, ref_{name}::kNumParameters, {}>(\"{name}\", \"{signal}\", {}, {}ULL);",
        profile.single,
        profile.upstream,
        continuous::control_mask(name)
    )
}

fn build_batch(
    src: &Path,
    target: &Path,
    names: &[String],
    batch: usize,
    profile: Profile,
) -> io::Result<()> {
    let cpp = format!("batch_{batch}.cpp");
    let executable = format!("batch_{batch}");
    let path = target.join(&cpp);
    let file = File::create(&path).map_err(path_error(&path))?;
    let mut code = BufWriter::new(file);
    let mut calls = Vec::new();
    writeln!(code, "#include \"reference.hpp\"")?;
    let is_au = src.ends_with("MacAU");
    if is_au {
        writeln!(code, "#include \"AUEffectBase.h\"")?;
    }
    for name in names {
        // Headers have global constants and some share preprocessor switches.
        writeln!(
            code,
            "namespace ref_{name} {{ using reference_random::rand;"
        )?;
        if is_au {
            write_au(&mut code, &mut calls, src, name, profile)?;
        } else {
            write_vst(&mut code, &mut calls, src, name, profile)?;
        }
    }
    writeln!(
        code,
        "int main(int argc, char **argv) {{if (argc != 2) return 1; testCase = argv[1];"
    )?;
    code.write_all(&calls)?;
    writeln!(code, "}}")?;
    code.flush().map_err(path_error(&path))?;
    let compiled = Command::new("clang++")
        .current_dir(target)
        .args([
            "-std=c++20",
            "-fno-access-control",
            "-fwrapv",
            "-fno-strict-float-cast-overflow",
            "-ffp-contract=off",
            "-Wno-multichar",
            "-Wno-deprecated-enum-float-conversion",
            "-Wno-unused-value",
            "-I.",
            "-I",
        ])
        .arg(src)
        .args([&cpp, "-o", &executable])
        .status()
        .map_err(|err| io::Error::new(err.kind(), format!("running clang++ for {cpp}: {err}")))?;
    if !compiled.success() {
        return Err(io::Error::other(format!(
            "compiling {cpp} failed ({compiled})"
        )));
    }
    // Some upstream kernels (e.g. DubSub) have function-local static RNG state.
    // Start a clean process for each case to reproduce a fresh plug-in instance.
    for case in 0..RATES.len() {
        let output = Command::new(target.join(&executable))
            .arg(case.to_string())
            .current_dir(target)
            .output()
            .map_err(path_error(&target.join(&executable)))?;
        if !output.status.success() {
            return Err(io::Error::other(format!(
                "{executable} failed in case {case} ({})\n{}",
                output.status,
                String::from_utf8_lossy(&output.stderr)
            )));
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let MakeReference { profile, root } = MakeReference::parse();
    let plugins = root.join("plugins");
    let source_dir = |suffix: &str| {
        let path = plugins.join(suffix);
        path.canonicalize().map_err(path_error(&path))
    };
    let au = source_dir("MacAU")?;
    let src = source_dir("LinuxVST/src")?;
    let vst_names = names_in(&src)?;
    if vst_names.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("no VST processors in {}", src.display()),
        ));
    }
    let au_names: Vec<_> = names_in(&au)?
        .into_iter()
        .filter(|n| !profile.single && vst_names.binary_search(n).is_err())
        .collect();
    let mut names: Vec<_> = vst_names
        .iter()
        .chain(&au_names)
        .map(String::as_str)
        .collect();
    names.sort_unstable();

    let target = profile.dir();
    fs::create_dir_all(target).map_err(path_error(target))?;
    let lock = profile.lock_file()?;
    lock.lock()?;
    let target = target.canonicalize()?;
    // An interrupted render must not leave a valid manifest for partial files.
    fs::write(target.join("effects.txt"), "")?;
    fs::write(
        target.join("AUEffectBase.h"),
        include_str!("../AUEffectBase.h"),
    )?;
    fs::write(
        target.join("reference.hpp"),
        include_str!("../reference.hpp"),
    )?;
    write_signals(&target, "signals", 0, &[])?;
    // kAlienSpaceship's second stage starts later than the ordinary test ends.
    write_signals(&target, "tail", 16, &[])?;
    write_signals(&target, "reflections", 16, &[])?;
    write_signals(&target, "space", 16, &[])?;
    write_signals(&target, "type", 0, &[])?;
    // Run past the default first beat at 44.1 kHz. A 13-way division
    // puts several nonintegral periods in the fixed cases, even at 192 kHz.
    write_signals(&target, "clock", 32, &[1.0, 0.125, 0.8125])?;
    // At 48 kHz, isolate feedback from any external input.
    write_signals(&target, "cluster", 0, &[])?;
    for prefix in [
        "plate",
        "modplate",
        "beyond",
        "hall",
        "cathedral",
        "monitor",
        "ditherbox",
        "xregion",
        "zregion",
        "zregion2",
        "alternating",
        "shelves",
        "quadratic",
        "curve",
        "logical",
        "dynamics",
        "strip",
        "guitar",
        "crick_bass",
        "grind_amp",
        "valve_amp",
        "skew_amp",
        "smooth",
        "balance",
        "bass",
        "channel",
        "beam",
        "dark",
        "echojam",
        "infinity",
        "infinity2",
    ] {
        write_signals(&target, prefix, 0, &[])?;
    }
    write_signals(&target, "shorten", 0, &[])?;
    write_signals(&target, "headroom", 0, &[])?;
    write_signals(&target, "servo", 2, &[])?;
    write_signals(&target, "sustain", 0, &[])?;
    // The old test stopped before the first repeat could feed the record head.
    write_signals(&target, "repeats", 16, &[1.0, 0.9, 0.5, 0.1, 0.5, 1.0])?;
    write_signals(&target, "aura", 1, &[])?;
    write_signals(&target, "grain", 2, &[])?;
    write_signals(&target, "overheads", 2, &[])?;
    // Both readers must splice during the first 3,200 active frames.
    write_signals(&target, "shift", 0, &[0.89, 0.974, 0.95, 0.2, 1.0])?;
    // Use the fixed control cases to exercise ten taps in inverse mode and the
    // reverb bypass at damping zero, with no predelay or distance filtering.
    write_signals(&target, "inverted", 0, &[1.0, 0.0, 0.0])?;
    write_signals(&target, "bypass", 0, &[0., 0., 0., 0., 1., 0., 0., 0.])?;
    // Room uses the ungated wet level in its internal delay taps.
    write_signals(&target, "room", 0, &[0.58, 0.2, 1.0, 0.8])?;
    let jobs = thread::available_parallelism()?.get().min(8);
    thread::scope(|scope| {
        let mut handles = Vec::new();
        if !au_names.is_empty() {
            handles.push(scope.spawn(|| build_batch(&au, &target, &au_names, jobs, profile)));
        }
        for (index, batch) in vst_names.chunks(vst_names.len().div_ceil(jobs)).enumerate() {
            let (src, target) = (&src, &target);
            handles.push(scope.spawn(move || build_batch(src, target, batch, index, profile)));
        }
        // Join every worker, including those that finish after a failed batch.
        let mut result = Ok(());
        for handle in handles {
            let batch = handle
                .join()
                .unwrap_or_else(|_| Err(io::Error::other("reference worker panicked")));
            result = result.and(batch);
        }
        result
    })?;
    fs::write(target.join("float-effects.txt"), au_names.join("\n"))?;
    publish_manifest(&target, &names)?;
    writeln!(
        io::stdout().lock(),
        "Wrote {} references to {}",
        names.len(),
        target.display()
    )?;
    Ok(())
}

fn publish_manifest(target: &Path, names: &[&str]) -> io::Result<()> {
    // A prefix of the single-precision list can itself look like a valid run.
    let pending = target.join("effects.tmp");
    let manifest = target.join("effects.txt");
    fs::write(&pending, names.join("\n")).map_err(path_error(&pending))?;
    fs::rename(pending, &manifest).map_err(path_error(&manifest))
}

fn names_in(src: &Path) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in src.read_dir().map_err(path_error(src))? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            let invalid = || {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("invalid effect directory {}", entry.path().display()),
                )
            };
            let name = entry.file_name().into_string().map_err(|_| invalid())?;
            if !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
                return Err(invalid());
            }
            names.push(name);
        }
    }
    names.sort_unstable();
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::MakeReference;
    use clap::{Parser, error::ErrorKind};
    use std::io;

    #[test]
    fn mastering_precision_preserves_the_formula_and_rejects_source_drift() {
        let mut source = "long double sample = x + y;\n".repeat(14);
        super::mastering_precision("MasteringMono", &mut source).unwrap();
        assert_eq!(source, "double sample = x + y;\n".repeat(14));
        assert!(super::mastering_precision("MasteringMono", &mut source).is_err());
        let mut other = "long double sample = x;".to_owned();
        super::mastering_precision("Other", &mut other).unwrap();
        assert_eq!(other, "long double sample = x;");
    }

    #[test]
    fn cabinet_probe_reopens_only_after_the_overload() {
        for prefix in ["grind_amp", "valve_amp", "skew_amp"] {
            let blocks = super::amp_blocks(prefix, 48_000);
            assert_eq!(blocks.len(), 2);
            assert_eq!((blocks[0].level, blocks[0].controls), (256., [0.; 4]));
            assert_eq!(
                (blocks[1].level, blocks[1].controls),
                (0., [0., 0., 1., 1.])
            );
        }
        assert!(super::amp_blocks("crick_bass", 48_000).is_empty());
    }

    #[test]
    fn publishing_replaces_the_empty_manifest_in_one_step() -> io::Result<()> {
        use std::fs;

        let dir = std::env::temp_dir().join(format!("rs-reference-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let manifest = dir.join("effects.txt");
        let original = dir.join("original");
        fs::write(&manifest, "")?;
        fs::hard_link(&manifest, &original)?;
        super::publish_manifest(&dir, &["Mackity", "Slew4"])?;
        let before = fs::read_to_string(original)?;
        let after = fs::read_to_string(manifest)?;
        fs::remove_dir_all(dir)?;
        assert_eq!(before, "");
        assert_eq!(after, "Mackity\nSlew4");
        Ok(())
    }

    #[test]
    fn reference_generator_requires_exactly_one_checkout() {
        let err = MakeReference::try_parse_from(["make-reference", "--upstream"]).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::MissingRequiredArgument);
        assert!(MakeReference::try_parse_from(["make-reference", "one", "two"]).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn checkout_keeps_native_path_bytes_with_flags_on_either_side() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let path = OsStr::from_bytes(b"checkout \xff");
        let args = MakeReference::try_parse_from([
            OsStr::new("make-reference"),
            OsStr::new("--f32"),
            path,
            OsStr::new("--upstream"),
        ])
        .unwrap();
        assert_eq!(args.root.as_os_str(), path);
        assert!(args.profile.single && args.profile.upstream);
    }
}

#[test]
fn one_rate_starts_with_a_full_buffer_and_preserves_the_tail() {
    let mut sizes = block_sizes(BUFFERED_START_RATE, 16);
    assert_eq!(sizes[0], 512);
    assert!(sizes[9..].iter().all(|&n| n == 2048));
    let mut usual = block_sizes(44_100, 16);
    assert_eq!(usual[0], 1);
    sizes.sort_unstable();
    usual.sort_unstable();
    assert_eq!(sizes, usual);
}
