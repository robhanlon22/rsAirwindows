//! Physical response and automation of channel processors.
use super::{
    find, load, load_small,
    rates::{check_response, rate_controls},
    render_in_blocks,
};
use airwindows_host::Vst3;
use std::f64::consts::TAU;

const RATES: [usize; 6] = [44_100, 48_000, 88_200, 96_000, 176_400, 192_000];

#[test]
fn channel_processors_keep_their_design_tone_balance() {
    // Five-tone chord, 0.68 on continuous controls, 100% wet. X2Buss
    // targets its 96 kHz console path, the others the 44.1 kHz response.
    for (name, target, tolerance) in [
        ("Air", -2.714, 0.005),
        ("Air3", 7.049, 0.008),
        ("Air4", 7.041, 0.015),
        ("Stonefire", 7.861, 0.008),
        ("StoneFireComp", 7.459, 0.005),
        ("Distance", 3.682, 0.005),
        ("Distance2", -3.504, 0.005),
        ("Distance3", -3.011, 0.005),
        ("AtmosphereBuss", -3.327, 0.005),
        ("AtmosphereChannel", -3.372, 0.005),
        ("Channel4", 1.809, 0.005),
        ("Channel5", -1.540, 0.005),
        ("Channel6", -2.550, 0.005),
        ("Channel7", -0.840, 0.005),
        ("Channel8", -0.837, 0.005),
        ("Channel9", -0.837, 0.005),
        ("ChannelX", -0.831, 0.005),
        ("X2Buss", 4.292, 0.005),
        ("Madoggy", 13.562, 0.12),
        ("SideDull", -0.775, 0.03),
        ("Sidepass", -1.649, 0.03),
        ("StereoFX", 1.588, 0.02),
        ("GuitarConditioner", -1.979, 0.17),
        ("DubPlate", -1.292, 0.02),
        ("DubPlate2", 5.423, 0.005),
        ("FromTape", 3.779, 0.005),
    ] {
        check_response(name, &rate_controls(name), target, tolerance);
    }
}

#[test]
fn gain_chase_follows_elapsed_time() {
    for name in [
        "AtmosphereBuss",
        "AtmosphereChannel",
        "PDBuss",
        "PDChannel",
        "Console5Channel",
        "Console5Buss",
        "Console5DarkCh",
    ] {
        let mut fx = load_small(find(name));
        for render in [Vst3::process, Vst3::process_f32] {
            let mut reference = [0.; 3];
            for rate in RATES {
                fx.reset();
                for (j, gain) in [0.1, 0.9, 0.2, 0.8].into_iter().enumerate() {
                    let mut l = vec![0.125; rate / 100];
                    let mut r = vec![-0.125; l.len()];
                    for (a, b) in l.chunks_mut(127).zip(r.chunks_mut(127)) {
                        let params = [gain, 0.65];
                        render(
                            &mut fx,
                            rate as f64,
                            &params[..find(name).params.len()],
                            a,
                            b,
                        );
                    }
                    if j > 0 {
                        // Read eight milliseconds into the edit after the declared latency.
                        let lag = find(name).latency_at(rate as f64) as usize;
                        let current = l[lag + rate * 8 / 1000];
                        if rate == 44_100 {
                            reference[j - 1] = current;
                        }
                        assert!(
                            (current - reference[j - 1]).abs() < 0.0001,
                            "{name} at {rate}, edit {j}: {current} vs {}",
                            reference[j - 1]
                        );
                    }
                }
            }
        }
    }
}

fn magnitude(samples: &[f64], rate: f64, hz: f64) -> f64 {
    let (mut re, mut im) = (0., 0.);
    for (i, &x) in samples.iter().enumerate() {
        let (s, c) = (TAU * hz * i as f64 / rate).sin_cos();
        re += x * c;
        im += x * s;
    }
    2. * re.hypot(im) / samples.len() as f64
}

#[test]
fn native_slew_limits_preserve_rate_and_avoid_the_design_alias() {
    // The third harmonic of 15.07 kHz folds to 1.11 kHz at 44.1.
    // Total energy includes this alias. Measure the carrier separately.
    for name in ["Slew", "Sinew", "GoldenSlew", "GuitarConditioner"] {
        let desc = find(name);
        let guitar = name == "GuitarConditioner";
        let bound = if guitar {
            0.0081 + 0.0256
        } else {
            (1. - f64::from(0.68_f32)).powi(4)
        };
        for rate in RATES {
            let fs = rate as f64;
            let n = rate / 10;
            let tone: Vec<_> = (0..3 * n)
                .map(|i| 0.025 * (TAU * 15_070. * (i % n) as f64 / fs).sin())
                .collect();
            for single in [false, true] {
                let mut l = tone.clone();
                let mut r = l.clone();
                render_in_blocks(desc, &rate_controls(name), single, fs, 512, &mut l, &mut r);
                let tail = &l[2 * n..];
                let slope = tail
                    .windows(2)
                    .map(|y| (y[1] - y[0]).abs())
                    .fold(0., f64::max)
                    * fs
                    / 44100.;
                assert!(
                    (slope - bound).abs() < 1e-6,
                    "{name} at {rate}, step {slope}"
                );
                let carrier = magnitude(tail, fs, 15_070.);
                let alias = magnitude(tail, fs, 1110.) / carrier;
                let gain = 20. * (carrier / 0.025).log10();
                let target = match name {
                    "GuitarConditioner" => -2.55,
                    "GoldenSlew" => -12.25,
                    _ => -12.1,
                };
                assert!(
                    (gain - target).abs() < if name == "GoldenSlew" { 0.26 } else { 0.12 },
                    "{name} at {rate}, gain {gain} dB"
                );
                if rate < 88200 {
                    assert!(alias < 0.11, "{name} at {rate} leaked 1.11 kHz: {alias}");
                } else {
                    assert!(alias < 0.01, "{name} at {rate} replayed 1.11 kHz: {alias}");
                }
            }
        }
    }
}

#[test]
fn coarse_edits_stay_smooth_through_reported_latency() {
    // Replay the same triangular sweep twice. Hold one edit in the second
    // rendering to separate its contribution from the incoming waveform.
    const WARM: usize = 2048;
    for (name, id, edit) in [
        ("Dynamics4", 0, 1952),
        ("Dynamics4Mono", 0, 1952),
        ("Huge", 0, 32),
        ("DustBunny", 0, 1184),
        ("DustBunny", 0, 1312),
        ("Sweeten", 0, 1056),
        ("BassDrive", 1, 1056),
        ("Density2", 0, 1056),
        ("MultiBandDistortion", 2, 1056),
        ("Loud", 0, 1056),
        ("Compresaturator", 0, 1056),
        ("Distance", 0, 1696),
        ("FromTape", 3, 928),
        ("DubPlate2", 1, 1056),
        ("DubPlate2", 2, 1056),
        ("X2Buss", 2, 1056),
        ("X2Buss", 3, 1056),
        ("X2Buss", 8, 1056),
    ] {
        let desc = find(name);
        let mut fx = load(desc);
        for fs in [48_000., 192_000.] {
            let start = WARM + edit;
            let len = start + desc.latency_at(fs) as usize + 32;
            for process in [Vst3::process, Vst3::process_f32] {
                let [changed, held] = [false, true].map(|skip| {
                    fx.reset();
                    let mut params: Vec<_> = desc.params.iter().map(|p| p.default).collect();
                    let [mut l, mut r] = [(100., 0.), (150., 0.19)].map(|(hz, phase)| {
                        (0..len)
                            .map(|i| 0.25 * (TAU * hz * i as f64 / fs + phase * TAU).sin())
                            .collect::<Vec<_>>()
                    });
                    for i in (0..len).step_by(32) {
                        if i != start || !skip {
                            let position = i.saturating_sub(WARM);
                            params[id] = position.min(2048 - position) as f32 / 1024.;
                        }
                        let end = (i + 32).min(len);
                        process(&mut fx, fs, &params, &mut l[i..end], &mut r[i..end]);
                    }
                    [l, r]
                });
                for (a, b) in changed.iter().zip(held) {
                    let difference = (start..len)
                        .map(|i| ((a[i] - a[i - 1]) - (b[i] - b[i - 1])).abs())
                        .fold(0., f64::max);
                    assert!(
                        difference < 0.02,
                        "{name} control {id} at {fs}, edit step {difference}"
                    );
                }
            }
        }
    }
}

#[test]
fn calibrated_drives_keep_their_tone_balance() {
    for (name, gain) in [
        ("BassDrive", 17.1045),
        ("Density", 10.6328),
        ("Density2", 9.4350),
        ("Drive", 4.1807),
        ("DrumSlam", 7.8667),
        ("HardVacuum", 5.9169),
        ("Loud", 7.2853),
    ] {
        check_response(name, &rate_controls(name), gain, 0.052);
    }
    // Projecting a single band avoids counting the harmonics close
    // to the wet signal's reconstruction cutoff as crossover gain.
    let name = "MultiBandDistortion";
    for rate in RATES {
        for single in [false, true] {
            let db = super::rates::sine_gain(name, &rate_controls(name), rate, 6010., single);
            assert!((db - 19.4014).abs() < 0.015, "{name} at {rate} Hz, {db} dB");
        }
    }
}

#[test]
fn density_crosses_integer_stage_boundaries_without_a_step() {
    for name in ["Density", "Density2"] {
        let mut fx = load(find(name));
        let boundary = (1. + 2_f32.sqrt()) / 5.;
        for rate in RATES {
            for process in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                let mut previous = 0.;
                for (i, drive) in [boundary - 0.0001, boundary + 0.0001]
                    .into_iter()
                    .enumerate()
                {
                    let mut left = [0.125; 1024];
                    let mut right = [-0.125; 1024];
                    process(
                        &mut fx,
                        rate as f64,
                        &[drive, 0., 1., 1.],
                        &mut left,
                        &mut right,
                    );
                    if i == 0 {
                        previous = left[1023];
                        continue;
                    }
                    let start = previous;
                    for x in left {
                        assert!(
                            (x - previous).abs() < 0.006,
                            "{name} at {rate} Hz, {previous} to {x}"
                        );
                        previous = x;
                    }
                    assert!(
                        (previous - start).abs() > 0.04,
                        "{name} did not reach the new stage"
                    );
                }
            }
        }
    }
}

#[test]
fn console_feedback_and_centering_hold_their_design_response() {
    for (name, gain) in [
        ("C5RawBuss", -0.2334),
        ("C5RawChannel", -0.2789),
        ("Console5Buss", -3.5174),
        ("Console5Channel", -3.5385),
        ("Console5DarkCh", -3.5610),
        ("PDBuss", -3.3294),
        ("PDChannel", -3.3738),
    ] {
        check_response(name, &rate_controls(name), gain, 0.03);
    }
}
#[test]
fn short_buss_accumulates_feedback_over_physical_time() {
    let mut fx = load(find("ShortBuss"));
    for render in [Vst3::process, Vst3::process_f32] {
        for control in [0., 1.] {
            let mut reference = [0.; 3];
            for rate in RATES {
                fx.reset();
                // Constant drive exposes the nonlinear memory even when
                // an ordinary bipolar sine has very little net charge.
                for (step, milliseconds) in [10, 20, 30].into_iter().enumerate() {
                    let mut left = vec![0.75; rate * milliseconds / 1000];
                    let mut right = vec![-0.75; left.len()];
                    for (a, b) in left.chunks_mut(173).zip(right.chunks_mut(173)) {
                        render(&mut fx, rate as f64, &[control, 1.], a, b);
                    }
                    let level = left[left.len() - 1];
                    if rate == 44100 {
                        reference[step] = level;
                    }
                    assert!(
                        (level - reference[step]).abs() < 0.001,
                        "ShortBuss {rate} Hz at control {control} step {step}, {level} vs {}",
                        reference[step]
                    );
                }
            }
        }
    }
}

fn driven_level(name: &str, controls: &[f32], hz: f64, rate: usize, single: bool) -> f64 {
    let fs = rate as f64;
    let n = rate / 10;
    let lag = find(name).latency_at(fs) as usize;
    let (mut l, mut r): (Vec<_>, Vec<_>) = (0..3 * n + lag)
        .map(|i| {
            let (s, c) = (TAU * hz * (i % n) as f64 / fs).sin_cos();
            (0.5 * s, 0.41 * c)
        })
        .unzip();
    render_in_blocks(find(name), controls, single, fs, 257, &mut l, &mut r);
    let sum = l[2 * n + lag..].iter().map(|x| x * x).sum::<f64>();
    10. * (8. * sum / n as f64).log10()
}

#[test]
fn nonlinear_tone_balance_includes_driven_slew_and_zero_crossings() {
    // The quiet chord never reaches the midpoint or attack limiters.
    // A periodic 170 Hz sine also puts several exact zeros on the
    // design grid, where roundoff used to flip the entire random walk.
    for (name, controls, hz, target, tolerance) in [
        ("HighImpact", &[0.68, 0.68, 1.][..], 15_070., 0.381, 0.01),
        ("PurestAir", &[0.68, 0.68, 1.], 19_650., -1.882, 0.025),
        ("PurestDrive", &[0.68], 15_070., -0.020, 0.006),
        ("Hypersoft", &[0.68; 4], 15_070., 11.503, 0.045),
        ("Texturize", &[0.32, 0.32, 1.], 170., 6., 0.16),
        ("DustBunny", &[0.68], 6_010., -0.083, 0.09),
        ("Gringer", &[], 9_870., -6.989, 0.04),
    ] {
        for rate in RATES {
            for single in [false, true] {
                let gain = driven_level(name, controls, hz, rate, single);
                assert!(
                    (gain - target).abs() < tolerance,
                    "{name} {rate} Hz, single {single}, {gain} dB"
                );
            }
        }
    }
}

#[test]
fn sweeten_preserves_the_second_harmonic_not_just_the_carrier() {
    let hz = 6010.;
    for rate in [44_100, 48_000, 88_200, 96_000, 144_000, 176_400, 192_000] {
        let n = rate / 10;
        let fs = rate as f64;
        // Each prefilter contributes twice to the second harmonic after
        // squaring. Each postfilter acts once at twice the source frequency.
        let stages = (rate / 44_100) as i32;
        let angle = std::f64::consts::PI * hz / fs;
        let target = 0.125 * angle.cos().powi(2 * stages) * (2. * angle).cos().powi(stages);
        for single in [false, true] {
            let mut l: Vec<_> = (0..2 * n)
                .map(|i| 0.5 * (TAU * hz * i as f64 / fs).sin())
                .collect();
            let mut r = l.clone();
            render_in_blocks(find("Sweeten"), &[1.], single, fs, 257, &mut l, &mut r);
            let level = magnitude(&l[n..], fs, 2. * hz);
            assert!(
                (level - target).abs() < 1e-6,
                "{rate} Hz, {level} expected {target}"
            );
        }
    }
}

#[test]
fn impact_crosses_a_whole_stage_without_a_step() {
    let mut fx = load(find("HighImpact"));
    for rate in RATES {
        for process in [Vst3::process, Vst3::process_f32] {
            fx.reset();
            let mut last = 0.;
            for impact in [0.3999, 0.4001] {
                let mut left = [0.125; 1024];
                let mut right = [-0.125; 1024];
                process(
                    &mut fx,
                    rate as f64,
                    &[impact, 1., 1.],
                    &mut left,
                    &mut right,
                );
                if impact > 0.4 {
                    let start = last;
                    for x in left {
                        assert!((x - last).abs() < 0.004, "{rate} Hz, {last} to {x}");
                        last = x;
                    }
                    assert!((last - start).abs() > 0.03, "{rate} Hz, missing stage");
                }
                last = left[1023];
            }
        }
    }
}

#[test]
fn driven_desk_references_include_slew_feedback_and_harmonic_control() {
    // Signals hot enough to cross the limits exercise the reconstructed
    // waveform, including the clipping sidebands.
    for (name, controls, frequency, target) in [
        ("Channel4", &[0., 0.68][..], 15_070., -4.007),
        ("Channel5", &[0., 0.68, 0.68], 15_070., -7.357),
        ("Channel6", &[0., 0.68, 0.68], 15_070., -7.973),
        ("Channel7", &[0., 0.68, 0.68], 15_070., -6.856),
        ("Channel8", &[0., 0.68, 0.68], 15_070., -3.880),
        ("Channel9", &[0., 0.68, 0.68], 15_070., -3.880),
        ("ChannelX", &[0., 0.68, 0.68], 15_070., -3.800),
        ("ChannelX", &[0.75, 0.87, 0.75], 18_000., -11.206),
        ("AtmosphereBuss", &[1.], 19_650., -4.828),
        ("AtmosphereChannel", &[1.], 19_650., -4.984),
        ("Desk4", &[0.57, 0.87, 0.75, 0.24, 0.91, 1.], 1390., -10.795),
        ("Huge", &[0.57, 0.87], 9870., 1.307),
    ] {
        for rate in RATES {
            for single in [false, true] {
                let level = driven_level(name, controls, frequency, rate, single);
                assert!(
                    (level - target).abs() < 0.04,
                    "{name} at {rate}, single {single}, RMS {level} dB"
                );
            }
        }
    }
}

#[test]
fn alternating_drive_banks_keep_upper_treble_level() {
    // At 48 kHz an interpolated feedback value attenuated these
    // crossover bands even with no added saturation.
    for (name, controls, target) in [
        ("DrumSlam", &[0., 1., 1.][..], 2.765),
        ("Drive", &[0.57, 0.87, 0.75, 1.], -4.194),
        ("Density", &[0.57, 0.87, 0.75, 1.], 0.966),
        ("HardVacuum", &[0.57, 0.87, 0.75, 0.24, 1.], 11.840),
    ] {
        for rate in RATES {
            for single in [false, true] {
                let level = driven_level(name, controls, 19650., rate, single);
                assert!(
                    (level - target).abs() < 0.04,
                    "{name} at {rate} Hz, single {single}, {level} dB"
                );
            }
        }
    }
}

#[test]
fn difference_feedback_and_peak_detection_preserve_driven_levels() {
    // The smaller of two consecutive magnitudes and the nonlinear
    // difference servo both depend on the exact interval between samples.
    for (name, controls, frequency, target) in [
        ("C5RawBuss", &[0.][..], 19650., -0.863),
        ("C5RawChannel", &[0.], 19650., 1.502),
        ("Console5Buss", &[1.], 19650., -0.854),
        ("Console5Channel", &[1.], 19650., 1.507),
        ("Console5DarkCh", &[1.], 19650., -1.258),
        ("VariMu", &[0.57, 0.87, 0.75, 1.], 6010., -1.920),
        (
            "Pressure5",
            &[0.57, 0.87, 0.75, 0.24, 0.91, 1.],
            19650.,
            4.458,
        ),
    ] {
        for rate in RATES {
            for single in [false, true] {
                let level = driven_level(name, controls, frequency, rate, single);
                assert!(
                    (level - target).abs() < 0.03,
                    "{name} at {rate} Hz, single {single}, {level} dB"
                );
            }
        }
    }
}

#[test]
fn a_trim_jump_cannot_reach_the_direct_high_band() {
    for name in [
        "AtmosphereBuss",
        "AtmosphereChannel",
        "Console5Buss",
        "Console5Channel",
        "Console5DarkCh",
    ] {
        let mut fx = load_small(find(name));
        for rate in RATES {
            for process in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                for gain in [1., 0.] {
                    let mut left = [0.25; 1024];
                    let mut right = [-0.25; 1024];
                    process(&mut fx, rate as f64, &[gain], &mut left, &mut right);
                    if gain == 0. {
                        let lag = find(name).latency_at(rate as f64) as usize;
                        // Include the interpolation kernel's pre-response.
                        let peak = left[..lag + 64]
                            .windows(2)
                            .map(|w| (w[1] - w[0]).abs())
                            .fold(0., f64::max);
                        assert!(peak < 0.001, "{name} at {rate} Hz, trim step {peak}");
                    }
                }
            }
        }
    }
}

#[test]
fn velocity_reversals_do_not_turn_into_bass_notes() {
    for (name, controls, target) in [
        ("Slew", &[0.57][..], -30.05),
        ("Sinew", &[0.57], -30.05),
        ("GuitarConditioner", &[], -30.36),
    ] {
        for rate in RATES {
            for single in [false, true] {
                // A 19.65 kHz input at 0.5 peak previously generated
                // enough foldback to move the RMS level by over 10 dB.
                let level = driven_level(name, controls, 19650., rate, single);
                assert!(
                    (level - target).abs() < 0.08,
                    "{name} at {rate} Hz, single {single}, {level} dB"
                );
            }
        }
    }
}

#[test]
fn gentle_impulses_survive_the_slew_interpolator_intact() {
    for name in ["Slew", "Sinew", "GoldenSlew"] {
        let desc = find(name);
        for rate in RATES {
            let lag = desc.latency_at(rate as f64) as usize;
            let expected = if name == "GoldenSlew" {
                usize::from(rate < 192000) * 47
            } else {
                usize::from(rate < 88200) * 24
            };
            assert_eq!(lag, expected);
            for single in [false, true] {
                let mut left = [1e-12; 256];
                left[97] = 0.0001;
                let mut right = left.map(|x| -x);
                render_in_blocks(
                    desc,
                    &[0.68],
                    single,
                    rate as f64,
                    31,
                    &mut left,
                    &mut right,
                );
                for i in lag..left.len() {
                    let target = if i == 97 + lag { 0.0001 } else { 1e-12 };
                    assert!(
                        (left[i] - target).abs() < 1e-10 && (right[i] + target).abs() < 1e-10,
                        "{name} at {rate}, frame {i}"
                    );
                }
            }
        }
    }
}

#[test]
fn the_golden_slew_cascade_keeps_the_carrier_above_its_foldback_floor() {
    let desc = find("GoldenSlew");
    for rate in RATES {
        let fs = rate as f64;
        let n = rate / 10;
        for single in [false, true] {
            let mut left: Vec<_> = (0..3 * n)
                .map(|i| 0.5 * (TAU * 19650. * (i % n) as f64 / fs).sin())
                .collect();
            let mut right = left.clone();
            render_in_blocks(desc, &[0.68], single, fs, 229, &mut left, &mut right);
            let tail = &left[2 * n..];
            let carrier = 20. * (magnitude(tail, fs, 19650.) / 0.5).log10();
            let total = 10. * (8. * tail.iter().map(|x| x * x).sum::<f64>() / n as f64).log10();
            // At 96 kHz the carrier was below -55 dB with aliases
            // accounting for nearly all of the -22 dB output.
            assert!(
                (carrier + 41.1).abs() < 0.35 && (total + 35.65).abs() < 0.18,
                "{rate} Hz: {carrier} dB carrier, {total} dB total"
            );
        }
    }
}

#[test]
fn curvature_windows_keep_their_top_octave_notches() {
    // A hot carrier saturates the second-difference envelope. This
    // leaves just the fully engaged moving averages and fractional stage.
    for (name, amount, hz, reference) in [
        ("Slew4Mod", 0.68, 15070., -52.35),
        ("Slew4Mod", 0.57, 19650., -6.11),
    ] {
        for rate in RATES {
            for single in [false, true] {
                let db = driven_level(name, &[amount], hz, rate, single);
                assert!(
                    (db - reference).abs() < 0.12,
                    "{name} {rate} {hz} Hz: {db} dB"
                );
            }
        }
    }
}

#[test]
fn slew_sonic_keeps_the_clipped_third_without_reclipping_the_fundamental() {
    let desc = find("SlewSonic");
    for rate in [
        44_100usize,
        48_000,
        88_200,
        95_999,
        96_000,
        96_001,
        176_400,
        192_000,
    ] {
        let fs = rate as f64;
        let n = rate / 10;
        for single in [false, true] {
            // A .18 carrier reaches .986 at the clipper. The other
            // channel is 8.75 dB over and must leave this one untouched.
            let (mut l, mut r): (Vec<_>, Vec<_>) = (0..3 * n)
                .map(|i| {
                    let tone = (TAU * 15070. * i as f64 / fs).sin();
                    (tone * 0.5, tone * 0.18)
                })
                .unzip();
            render_in_blocks(desc, &[0.68; 2], single, fs, 197, &mut l, &mut r);
            let tail = &l[2 * n..];
            let carrier = magnitude(tail, fs, 15070.);
            let clean = magnitude(&r[2 * n..], fs, 15070.);
            assert!((clean - 0.98643).abs() < 0.001, "{rate} Hz: clean {clean}");
            assert!((carrier - 1.).abs() < 0.02, "{rate} Hz: clipped {carrier}");
            if rate == 96000 {
                let third = 20. * (magnitude(tail, fs, 45210.) / carrier).log10();
                assert!((third + 11.21).abs() < 0.1, "clipped third {third} dBc");
            }
            if rate == 44100 {
                // Reapplying the host clip without headroom produced
                // an audible 1.11 kHz fold at .087 peak.
                assert!(magnitude(tail, fs, 1110.) < 0.012);
            }
        }
    }
}

#[test]
fn a_two_sample_input_cannot_leave_a_slew_cycle_or_a_raw_console_offset() {
    for (name, controls, attack) in [
        ("Channel8", &[0., 0., 1.][..], [1. / 32., -0.25]),
        ("Channel9", &[0., 0., 1.], [1. / 32., -0.25]),
        ("ChannelX", &[0., 0., 1.], [1. / 32., -0.25]),
        ("ChannelX", &[1., 0., 1.], [0.96875, 0.]),
        ("C5RawChannel", &[0.], [0.25, 0.5]),
        ("C5RawBuss", &[0.], [0.25, 0.5]),
    ] {
        let raw = name.starts_with("C5Raw");
        for rate in RATES {
            for single in [false, true] {
                // C5Raw inverts the signal. Drain the offset even over
                // a quiet floor, retaining that floor and the live side.
                let floor = if raw && single { 3e-6 } else { 0. };
                let mut l = vec![floor; rate / 5];
                let mut r = vec![0.125; l.len()];
                l[..2].copy_from_slice(&attack);
                render_in_blocks(
                    find(name),
                    controls,
                    single,
                    rate as f64,
                    256,
                    &mut l,
                    &mut r,
                );
                if raw && rate == 44100 {
                    assert!(l[2048].abs() > 0.01, "{name} cut short the hold");
                    assert!((r[r.len() - 1] + 0.125).abs() < 1e-7);
                }
                assert!(
                    l[l.len() - 256..].iter().all(|v| (v + floor).abs() < 2e-7),
                    "{name} {rate} Hz, single {single}, last pair {:?}",
                    &l[l.len() - 2..]
                );
            }
        }
    }
}

#[test]
fn a_single_edit_on_the_first_silent_frame_cannot_replay_the_attack() {
    for (name, index, value) in [
        ("Channel4", 0, 1.),
        ("Channel5", 0, 1.),
        ("Channel6", 0, 1.),
        ("Channel7", 0, 1.),
        ("Channel8", 0, 1.),
        ("ChannelX", 0, 1.),
        ("Slew4Mod", 0, 1.),
        ("Donut", 2, 0.),
        ("Donut", 4, 1.),
    ] {
        let d = find(name);
        let p: Vec<_> = d.params.iter().map(|param| param.default).collect();
        let mut edit = p.clone();
        edit[index] = value;
        let mut fx = load(d);
        for rate in [44100., 48000., 96000., 192000.] {
            let lag = d.latency_at(rate) as usize;
            let warm = 2 * lag + (rate * 0.019) as usize;
            let len = 2 * lag + (rate * 0.008) as usize;
            for process in [Vst3::process, Vst3::process_f32] {
                let [baseline, changed] = [&p, &edit].map(|first| {
                    fx.reset();
                    let (mut l, mut r): (Vec<_>, Vec<_>) = (0..warm)
                        .map(|i| {
                            let w = TAU * (i as f64 - warm as f64) / rate;
                            (
                                0.22 * (137. * w).sin()
                                    + 0.18 * (1597. * w).cos()
                                    + 0.13 * (4171. * w).cos(),
                                -0.28 * (619. * w).cos() + 0.11 * (10347. * w).sin(),
                            )
                        })
                        .unzip();
                    for (a, b) in l.chunks_mut(1024).zip(r.chunks_mut(1024)) {
                        process(&mut fx, rate, &p, a, b);
                    }
                    let (mut l, mut r) = (vec![0.; len], vec![0.; len]);
                    process(&mut fx, rate, first, &mut l[..1], &mut r[..1]);
                    process(&mut fx, rate, &p, &mut l[1..], &mut r[1..]);
                    [l, r]
                });
                for (a, b) in baseline.into_iter().zip(changed) {
                    let mut previous = 0.;
                    for (x, y) in a.into_iter().zip(b) {
                        let difference = x - y;
                        assert!(
                            (difference - previous).abs() < 0.006,
                            "{name} control {index}, {rate} Hz, {previous} to {difference}"
                        );
                        previous = difference;
                    }
                }
            }
        }
    }
}
