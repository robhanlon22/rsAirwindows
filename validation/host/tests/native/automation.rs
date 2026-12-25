//! Automation, overload recovery and latency regressions.
use super::{find, load, load_small, render_in_blocks};
use airwindows_catalog::CATALOG;
use airwindows_host::Vst3;

#[derive(Clone, Copy, Debug)]
enum Sweep {
    Maximum,
    Minimum,
    Midpoint,
    Alternating,
    Inverse,
    Flip,
    RandomEnds,
    Random,
    Defaults,
    Hold,
}

fn exercise(
    name: &str,
    rate: u32,
    sweep: Sweep,
    amplitude: f64,
    blocks: usize,
    single: bool,
    limit: f64,
) {
    use Sweep::*;
    let d = find(name);
    let mut processor = load_small(d);
    let mut params = vec![0.0; d.params.len()];
    let mut seed = 1973u32;
    let mut draw = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        f64::from(seed) / f64::from(u32::MAX)
    };
    let mut frames = 0;
    for block in 0..blocks {
        for (i, param) in params.iter_mut().enumerate() {
            *param = match sweep {
                Maximum => 1.0,
                Minimum => 0.0,
                Midpoint => 0.5,
                Alternating => (i % 2) as f32,
                Inverse => ((i + 1) % 2) as f32,
                Flip => ((i + block) % 2) as f32,
                RandomEnds => f32::from(draw() >= 0.5),
                Random => draw() as f32,
                Defaults => d.params[i].default,
                Hold => f32::from((block / 16) % 2 == 0),
            };
        }
        let short = matches!(sweep, Flip | RandomEnds | Random | Defaults | Hold) && block % 4 == 0;
        let len = if short { 1 } else { 257 };
        let mut left = [0.0; 257];
        let mut right = left;
        for i in 0..len {
            let frame = frames + i;
            let x = match (frame / 1024) % 5 {
                0 if frame % 2 == 0 => 1.0,
                0 => -1.0,
                1 => 0.0,
                2 => 1.0,
                3 => (frame as f64 * 0.105).sin(),
                _ => draw() * 2.0 - 1.0,
            };
            left[i] = x * amplitude;
            if frame % 7 != 1 {
                right[i] = (draw() * 2.0 - 1.0) * amplitude;
            }
        }
        let (l, r) = (&mut left[..len], &mut right[..len]);
        if single {
            processor.process_f32(rate.into(), &params, l, r);
        } else {
            processor.process(rate.into(), &params, l, r);
        }
        for sample in l.iter().chain(r.iter()) {
            assert!(
                sample.abs() < limit,
                "{name} {rate} Hz {sweep:?} single={single} block {block} produced {sample}"
            );
        }
        frames += len;
    }
}

#[test]
fn feedback_remains_bounded_through_abrupt_retuning() {
    use Sweep::*;
    for (name, rate, sweep, blocks) in [
        ("Baxandall2", 192000, RandomEnds, 1024),
        ("BiquadNonLin", 44100, Hold, 256),
        ("Capacitor2", 44100, Maximum, 64),
        ("ConsoleR", 48000, RandomEnds, 64),
        ("ConsoleX2Pre", 192000, Flip, 1024),
        ("ConsoleXBuss", 48000, RandomEnds, 1024),
        ("DubCenter", 44100, RandomEnds, 64),
        ("DubSub", 44100, RandomEnds, 64),
        ("Edge", 44100, Flip, 512),
        ("Isolator2", 44100, Flip, 64),
        ("MidBump", 88200, RandomEnds, 1024),
        ("PitchDelay", 88200, Flip, 512),
        ("Preponderant", 44100, RandomEnds, 1024),
        ("SmoothEQ", 44100, Flip, 64),
        ("SmoothEQ2", 192000, Flip, 1024),
        ("TapeDelay", 44100, Alternating, 64),
        ("TapeDelay2", 44100, RandomEnds, 512),
    ] {
        for single in [false, true] {
            exercise(name, rate, sweep, 1.0, blocks, single, 4096.0);
        }
    }
}

#[test]
fn overloaded_nonlinear_stages_recover() {
    use Sweep::*;
    for (name, rate, sweep) in [
        ("AngleFilter", 44100, Maximum),
        ("BiquadStack", 44100, RandomEnds),
        ("ConsoleRMono", 96000, RandomEnds),
        ("DeEss", 44100, Midpoint),
        ("Fracture2", 44100, Maximum),
        ("Parametric", 48000, RandomEnds),
        ("PointyGuitar", 132300, RandomEnds),
        ("Verbity2", 44100, Alternating),
    ] {
        for single in [false, true] {
            exercise(name, rate, sweep, 2.0, 96, single, 4096.0);
        }
    }
}

#[test]
fn res_eq_default_mix_and_bypass_share_the_declared_delay() {
    let d = find("ResEQ");
    let params: Vec<_> = d.params.iter().map(|p| p.default).collect();
    for rate in [44100.0, 48000.0, 96000.0, 192000.0] {
        let delay = d.latency_at(rate);
        let len = delay as usize + 4;
        let mut input_l = vec![0.; len];
        let mut input_r = vec![0.; len];
        input_l[..4].copy_from_slice(&[0.5, -0.25, 0.125, 0.375]);
        input_r[..4].copy_from_slice(&[-0.125, 0.25, -0.375, 0.5]);
        let (mut left, mut right) = (input_l.clone(), input_r.clone());
        load(d).process(rate, &params, &mut left, &mut right);
        assert_eq!(&left[len - 4..], &input_l[..4]);
        assert_eq!(&right[len - 4..], &input_r[..4]);
        let mut bypass = airwindows_dsp::bypass::DryDelay::new(delay);
        bypass.capture(&input_l, &input_r, |i, frame| {
            assert_eq!(frame, [left[i], right[i]]);
        });
    }
}

#[test]
fn one_sample_lookahead_matches_bypass_across_blocks() {
    for name in [
        "ClipOnly",
        "ClipOnly2",
        "ClipOnly3",
        "ClipSoftly",
        "FinalClip",
        "ADClip9",
        "BeziComp",
        "BeziCompMono",
        "Console8BussOut",
        "Console8LiteBuss",
        "DitherMeDiskers",
        "DitherMeTimbers",
        "FatEQ",
        "Isolator3",
        "Mastering",
        "Mastering2",
        "MasteringMono",
        "PointyDeluxe",
        "Pop2",
        "Pressure5",
        "PunchyDeluxe2",
        "StudioTan",
        // ToTape7–9 include fractional lookahead and converter latency.
        // See delay_rates::tape_clip_lookahead_and_bypass_span_host_blocks.
        "X2Buss",
    ] {
        let d = find(name);
        // Isolate the fixed output stage from the tape speed modulation.
        let params: Vec<_> = d
            .params
            .iter()
            .map(|p| if p.name == "Flutter" { 0.0 } else { p.default })
            .collect();
        for rate in [44100.0, 48000.0, 88200.0, 96000.0, 176400.0, 192000.0] {
            for single in [false, true] {
                let mut processor = load(d);
                let delay = d.latency_at(rate);
                let mut bypass = airwindows_dsp::bypass::DryDelay::new(delay);
                // The limiter sees the final frame of the first callback.
                // At other rates its design-frame lookahead and the
                // converter share one host compensation delay.
                let arrival = 31 + delay as usize;
                let mut left = vec![0.; arrival + 1];
                let mut right = left.clone();
                left[31] = 0.125;
                right[31] = -0.125;
                bypass.advance(&left[..arrival], &right[..arrival]);
                for (l, r) in left.chunks_mut(32).zip(right.chunks_mut(32)) {
                    if single {
                        processor.process_f32(rate, &params, l, r);
                    } else {
                        processor.process(rate, &params, l, r);
                    }
                }
                // Allow one 16-bit quantization step before the impulse arrives.
                for channel in [&left, &right] {
                    assert!(channel[31].abs() <= 1.0 / 32768.0, "{name} at {rate} Hz");
                    assert!(channel[arrival].abs() > 1e-4, "{name} at {rate} Hz");
                }
                bypass.capture(&[0.0], &[0.0], |_, frame| {
                    assert_eq!(frame, [0.125, -0.125], "{name} at {rate} Hz");
                });
            }
        }
    }
}

#[test]
fn raw_quantizers_report_the_delayed_middle_sample() {
    for d in [find("RawGlitters"), find("RawTimbers")] {
        for rate in [44100., 48000., 88200., 96000., 176400., 192000.] {
            let delay = (rate / 44100_f64).ceil() as usize;
            assert_eq!(d.latency_at(rate) as usize, delay);
            let mut left = vec![0.; delay + 2];
            let mut right = left.clone();
            left[0] = 0.25;
            right[0] = -0.25;
            let mut fx = load(d);
            for (l, r) in left.chunks_mut(1).zip(right.chunks_mut(1)) {
                fx.process(rate, &[1.0, 0.0], l, r);
            }
            let step = 1.0 / 8_388_608.0;
            for (i, (&l, &r)) in left.iter().zip(&right).enumerate() {
                let want = if i == delay { 0.25 } else { 0. };
                assert!((l - want).abs() <= step && (r + want).abs() <= step);
            }
        }
    }
}

#[test]
fn chebyshev_overload_preserves_the_direct_signal() {
    for d in [find("Huge"), find("Pafnuty"), find("Pafnuty2")] {
        let params = vec![1.0; d.params.len()];
        let render = |input: f64| {
            let mut left = [input; 8];
            let mut right = [-input; 8];
            load(d).process(44100.0, &params, &mut left, &mut right);
            [left, right]
        };
        let normal = render(1.0);
        let hot = render(2.0);
        for (channel, extra) in [(0, 1.0), (1, -1.0)] {
            for i in 0..8 {
                assert!(
                    (hot[channel][i] - normal[channel][i] - extra).abs() < 1e-12,
                    "{}",
                    d.name
                );
            }
        }
    }
}

/// The catalog includes intentional gains as high as 65536 (BitShiftGain).
/// Allow a factor of two above its peak with 2x input. The targeted tests
/// above use a tighter threshold for the feedback and overload regressions.
#[test]
#[ignore = "extended seven-rate sweep over the entire catalog"]
fn sweep_entire_catalog() {
    use Sweep::*;
    let sweeps = [
        Maximum,
        Minimum,
        Midpoint,
        Alternating,
        Inverse,
        Flip,
        RandomEnds,
        Random,
        Defaults,
        Hold,
    ];
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
    std::thread::scope(|scope| {
        for worker in 0..workers {
            scope.spawn(move || {
                for d in CATALOG.iter().skip(worker).step_by(workers) {
                    for rate in [44100, 48000, 88200, 96000, 132300, 176400, 192000] {
                        for sweep in sweeps {
                            for single in [false, true] {
                                for (amplitude, blocks) in [(1.0, 64), (2.0, 96)] {
                                    exercise(
                                        d.name, rate, sweep, amplitude, blocks, single, 262144.0,
                                    );
                                }
                            }
                        }
                    }
                }
            });
        }
    });
}

#[test]
fn plate_tails_survive_overload_and_maximum_predelay() {
    for single in [false, true] {
        for name in ["kPlateA", "kPlateB", "kPlateC", "kPlateD"] {
            // Check a half-second predelay at a non-integral clock ratio.
            exercise(name, 64_000, Sweep::Maximum, 0.25, 140, single, 100.0);
        }
        for name in ["kPlate140", "kPlate240"] {
            let mut processor = load(find(name));
            let params = [1.0, 0.5, 1.0, 0.0, 1.0];
            let mut left = vec![2048.0; 8192];
            let mut right = left.clone();
            // Check recovery without resetting the tank between blocks.
            for _ in 0..2 {
                if single {
                    processor.process_f32(44100.0, &params, &mut left, &mut right);
                } else {
                    processor.process(44100.0, &params, &mut left, &mut right);
                }
                assert!(left.iter().chain(&right).all(|x| x.is_finite()), "{name}");
                left.fill(0.0);
                right.fill(0.0);
            }
        }
    }
}

#[test]
fn extreme_inputs_do_not_stall_the_reducer_or_overflow_distance() {
    let peak = f64::from(f32::MAX);
    for (name, params) in [
        ("DeRez", &[1.0, 0.0][..]),
        ("DeRez2", &[1.0, 0.0, 1.0, 1.0]),
        ("FastDistance", &[0.0]),
        ("Ultralight2", &[0.0; 6]),
    ] {
        assert_eq!(find(name).params.len(), params.len());
        for single in [false, true] {
            let mut processor = load(find(name));
            // Hold the same peak on one side and alternate signs on the other.
            let mut left = [peak; 256];
            let mut right = left;
            for sample in right.iter_mut().step_by(2) {
                *sample = -peak;
            }
            if single {
                processor.process_f32(48000.0, params, &mut left, &mut right);
            } else {
                processor.process(48000.0, params, &mut left, &mut right);
            }
            assert!(left.iter().chain(&right).all(|x| x.is_finite()), "{name}");
        }
    }
}

#[test]
fn shape_keeps_filter_history_across_host_buffers() {
    for single in [false, true] {
        let mut shape = load(find("Shape"));
        let mut render = |split| {
            shape.reset();
            let mut left = [0.25; 64];
            let mut right = [-0.125; 64];
            let mut process = |l: &mut [f64], r: &mut [f64]| {
                if single {
                    shape.process_f32(96000.0, &[0.2, 0.4], l, r);
                } else {
                    shape.process(96000.0, &[0.2, 0.4], l, r);
                }
            };
            if split {
                process(&mut left[..23], &mut right[..23]);
                process(&mut left[23..], &mut right[23..]);
            } else {
                process(&mut left, &mut right);
            }
            (left, right)
        };
        let (l, r) = render(false);
        let (other_l, other_r) = render(true);
        assert_ne!(l[0], l[23]);
        assert_eq!(&l[23..], &other_l[23..]);
        assert_eq!(&r[23..], &other_r[23..]);
    }
}

#[test]
fn highpass_and_lowpass_dither_the_returned_float_samples() {
    for (name, cutoff) in [("Highpass", 0.0), ("Lowpass", 1.0)] {
        let mut filter = load(find(name));
        let mut left = [0.25; 64];
        let mut right = [-0.125; 64];
        let controls = [cutoff, 0.5, 1.0];
        filter.process(44100.0, &controls, &mut left, &mut right);
        assert_eq!(left, [0.25; 64]);
        assert_eq!(right, [-0.125; 64]);
        filter.reset();
        filter.process_f32(44100.0, &controls, &mut left, &mut right);
        for (samples, input) in [(left, 0.25), (right, -0.125)] {
            assert!(
                samples.iter().any(|&x| x != input),
                "{name} discarded dither"
            );
            assert!(
                samples
                    .iter()
                    .all(|x| (x - input).abs() <= 2.0 * input.abs() * f64::from(f32::EPSILON))
            );
        }
    }
}

#[test]
fn bass_feedback_recovers_from_an_overloaded_transient() {
    for (name, peak) in [("BassKit", 4096.0), ("Deckwrecka", 32.0), ("DubSub2", 64.0)] {
        let descriptor = find(name);
        let params = vec![1.0; descriptor.params.len()];
        for single in [false, true] {
            let mut processor = load(descriptor);
            let mut left = [0.0; 2048];
            let mut right = [0.0; 2048];
            left[0] = peak;
            right[0] = peak;
            for _ in 0..2 {
                if single {
                    processor.process_f32(44100.0, &params, &mut left, &mut right);
                } else {
                    processor.process(44100.0, &params, &mut left, &mut right);
                }
                assert!(
                    left.iter()
                        .chain(&right)
                        .all(|x| x.is_finite() && x.abs() <= 8192.0),
                    "{name} left unstable feedback in the next samples"
                );
                left.fill(0.0);
                right.fill(0.0);
            }
        }
    }
}

#[test]
fn rapid_cutoff_switches_do_not_amplify_dirt_filter_history() {
    for single in [false, true] {
        let mut processor = load(find("Dirt"));
        // Switch again before the filter has settled.
        for block in 0..24 {
            let cutoff = f32::from(block % 2 == 0);
            let params = [1.0, cutoff, 1.0, 1.0, 1.0];
            let mut left = [1.0; 11];
            let mut right = [-1.0; 11];
            if single {
                processor.process_f32(44100., &params, &mut left, &mut right);
            } else {
                processor.process(44100., &params, &mut left, &mut right);
            }
            assert!(left.iter().chain(&right).all(|x| x.abs() < 16.0));
        }
    }
}

#[test]
fn extreme_levels_and_polarity_changes_cannot_poison_later_blocks() {
    // Hold a DC level, reverse polarity every sample, then let the state
    // decay. Check the wet signal and history without a reset between phases.
    for (name, peak, limit) in [
        ("Console8BussHype", 64.0, 128.0),
        ("Console8BussIn", 64.0, 128.0),
        ("Console8ChannelHype", 64.0, 128.0),
        ("Console8ChannelIn", 64.0, 128.0),
        ("Console8LiteBuss", 64.0, 128.0),
        ("Console8LiteChannel", 64.0, 128.0),
        ("Console8SubHype", 64.0, 128.0),
        ("Console8SubIn", 64.0, 128.0),
        ("ToTape5", 64.0, 128.0),
        ("FatEQ", 64.0, 1.0),
        ("HardVacuum", 1.0, 16.001),
        ("PurestConsole3Buss", 64.0, 32.001),
        ("PurestConsole3Channel", 64.0, 2.0),
        ("PurestWarm3", 8.0, 32.0),
        ("RetroBass", 8.0, 256.0),
        ("ConsoleR", 8.0, 128.0),
        ("ConsoleRMono", 8.0, 128.0),
    ] {
        let desc = find(name);
        let params = match name {
            "FatEQ" => vec![0., 0., 0., 0., 1.],
            "ConsoleR" | "ConsoleRMono" => vec![0.5; desc.params.len()],
            _ => vec![1.0; desc.params.len()],
        };
        for single in [false, true] {
            let mut processor = load(desc);
            for block in 0..24 {
                let mut left: [f64; 256] = std::array::from_fn(|i| match block {
                    0..=4 => peak,
                    5..=10 if i % 2 == 0 => peak,
                    5..=10 => -peak,
                    _ => 0.0,
                });
                let mut right = left.map(|x| -x);
                if single {
                    processor.process_f32(44100., &params, &mut left, &mut right);
                } else {
                    processor.process(44100., &params, &mut left, &mut right);
                }
                for sample in left.iter().chain(&right) {
                    assert!(
                        sample.abs() <= limit,
                        "{name} single={single} block={block} produced {sample}"
                    );
                }
            }
        }
    }
}

#[test]
fn thunder_survives_overload_on_the_sides_and_in_the_center() {
    for rate in [44_100.0, 192_000.0] {
        for single in [false, true] {
            for right in [-3072.0, 4096.0] {
                let mut processor = load(find("Thunder"));
                for block in 0..4 {
                    let mut l = [if block == 0 { 4096.0 } else { 0.0 }; 1024];
                    let mut r = [if block == 0 { right } else { 0.0 }; 1024];
                    if single {
                        processor.process_f32(rate, &[1.0, 1.0], &mut l, &mut r);
                    } else {
                        processor.process(rate, &[1.0, 1.0], &mut l, &mut r);
                    }
                    let limit = if block == 0 { 32768.0 } else { 1.0 };
                    for x in l.into_iter().chain(r) {
                        assert!(
                            x.abs() < limit,
                            "rate={rate} single={single} block={block} sample={x}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn one_corner_clip_full_voicing_cannot_latch_a_negative_sample_on_silence() {
    for single in [false, true] {
        let mut processor = load(find("OneCornerClip"));
        for block in 0..3 {
            let mut l = [if block == 0 { -0.03 } else { 0.0 }; 1024];
            let mut r = l;
            let params = [1.0, f32::from(block == 0), 1.0, 1.0, 1.0];
            if single {
                processor.process_f32(44_100.0, &params, &mut l, &mut r);
            } else {
                processor.process(44_100.0, &params, &mut l, &mut r);
            }
            if block == 2 {
                assert!(
                    l[1023].abs() < 1e-6 && r[1023].abs() < 1e-6,
                    "single={single} last samples {}, {}",
                    l[1023],
                    r[1023]
                );
            }
        }
    }
}

/// Test each lane separately. Processing a live channel must not inject the
/// denormal guard into its silent neighbour, even with every gain at maximum.
#[test]
fn high_gain_and_bias_do_not_excite_silent_channels() {
    for name in [
        "ChimeyGuitar2",
        "Creature",
        "XLowpass",
        "Distance2",
        "PointyDeluxe",
        "PointyDeluxe2",
        "PunchyDeluxe",
        "PunchyDeluxe2",
    ] {
        let desc = find(name);
        let controls = if name == "ChimeyGuitar2" {
            // Fully closing the speaker filter would mask the compressor gain.
            let mut params: Vec<_> = desc.params.iter().map(|p| p.default).collect();
            params[0] = 0.95;
            params
        } else {
            vec![1.0; desc.params.len()]
        };
        for rate in [44_100.0, 192_000.0] {
            for single in [false, true] {
                let mut processor = load(desc);
                for side in 0..2 {
                    processor.reset();
                    let mut peak = 0.0_f64;
                    for block in 0..16 {
                        let mut lanes = [[0.0; 256]; 2];
                        // Start in silence, then drive the opposite channel.
                        if block >= 4 {
                            lanes[1 - side][0] = 0.5;
                        }
                        let [left, right] = &mut lanes;
                        if single {
                            processor.process_f32(rate, &controls, left, right);
                        } else {
                            processor.process(rate, &controls, left, right);
                        }
                        for sample in lanes[side] {
                            assert!(sample.is_finite());
                            peak = peak.max(sample.abs());
                        }
                    }
                    assert!(
                        peak < 1e-7,
                        "{name} rate={rate} single={single} side={side} silent peak {peak}"
                    );
                }
            }
        }
    }
}
#[test]
fn changing_resolution_cannot_quantize_silence_to_a_full_step() {
    for name in ["DeRez", "DeRez2", "Pockey"] {
        let desc = find(name);
        for single in [false, true] {
            for initial in [0.0, 1.0] {
                let mut processor = load(desc);
                for resolution in [initial, 0.0, 1.0] {
                    let controls = [1.0, resolution, 1.0, 1.0];
                    let params = &controls[..desc.params.len()];
                    let mut left = vec![0.0; 4096];
                    let mut right = vec![0.0; 4096];
                    if single {
                        processor.process_f32(44_100.0, params, &mut left, &mut right);
                    } else {
                        processor.process(44_100.0, params, &mut left, &mut right);
                    }
                    for sample in left.into_iter().chain(right) {
                        assert!(
                            sample.abs() < 1e-7,
                            "{name} single={single} initial={initial} resolution={resolution} sample={sample}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn a_quiet_pockey_channel_stays_quiet_while_the_other_is_driven() {
    let mut p = load_small(find("Pockey"));
    for render in [Vst3::process, Vst3::process_f32] {
        p.reset();
        for level in [1., 0., 0.5] {
            let mut l = [0.25; 1024];
            let mut r = [0.; 1024];
            render(&mut p, 44_100., &[0., level, 1.], &mut l, &mut r);
            assert!(l.iter().any(|x| x.abs() > 0.01));
            assert!(r.iter().all(|x| x.abs() < 1e-7), "DeRez {level}");
        }
    }
}

#[test]
fn stationary_clocks_capture_the_same_frame_across_block_sizes() {
    for (name, settings, rate, frames, width, trigger) in [
        ("DeBez", &[0.234375, 0.5, 1.][..], 44_100., 12, 12, 0),
        ("DeRez3", &[0.875, 1., 1.], 44_100., 540, 30, 511),
        ("Pockey", &[1., 0., 1.], 44_100., 78, 3, 74),
        // Cover the non-integral host-to-filter ratio and both return windows.
        (
            "ZAcidLowpass",
            &[0.703125, 0., 1., 1., 0.1, 1.],
            47_933.629_035_869_13,
            192,
            3,
            5,
        ),
    ] {
        for single in [false, true] {
            let run = |n| {
                let mut l = vec![0.; frames];
                let mut r = l.clone();
                l[trigger] = 0.5;
                r[0] = -0.25;
                render_in_blocks(find(name), settings, single, rate, n, &mut l, &mut r);
                [l, r]
            };
            let split = run(1);
            let grouped = run(width);
            for (a, b) in split.iter().zip(&grouped) {
                for (i, (x, y)) in a.iter().zip(b).enumerate() {
                    assert!(
                        (x - y).abs() < 1e-12,
                        "{name} single={single} frame {i}: {x} vs {y}"
                    );
                }
            }
        }
    }
}

#[test]
fn take_care_preserves_the_tick_before_a_rate_change() {
    let mut p = load_small(find("TakeCare"));
    for render in [Vst3::process, Vst3::process_f32] {
        let mut run = |width| {
            p.reset();
            let mut settings = [0., 0., 0., 0., 0.0546875, 0., 1., 1.];
            let mut l = vec![0.; 14_400];
            let mut r = l.clone();
            l[0] = 0.5;
            r[0] = -0.25;
            // Four ticks at 1/9. Both schedules then request full
            // speed and ease into it over 88 design samples (34 ticks).
            for i in (0..28).step_by(width) {
                render(
                    &mut p,
                    44_100.,
                    &settings,
                    &mut l[i..i + width],
                    &mut r[i..i + width],
                );
            }
            settings[4] = 0.5;
            render(&mut p, 44_100., &settings, &mut l[28..29], &mut r[28..29]);
            for (x, y) in l[29..].chunks_mut(512).zip(r[29..].chunks_mut(512)) {
                render(&mut p, 44_100., &settings, x, y);
            }
            [l, r]
        };
        let split = run(1);
        let grouped = run(28);
        for (a, b) in split.iter().zip(grouped) {
            assert!(a[..14_376].iter().all(|x| x.abs() < 1e-6));
            assert!(a[14_376].abs() > 1e-4);
            assert!(a.iter().eq(&b), "TakeCare moved the first echo");
        }
    }
}

#[test]
fn stationary_ring_carriers_keep_the_same_polarity_and_level() {
    for (name, controls) in [
        ("RingModulator", &[1., 1., 0., 1.][..]),
        ("RingModulatorMono", &[1., 0., 1.]),
    ] {
        let mut p = load_small(find(name));
        for process in [Vst3::process, Vst3::process_f32] {
            // The two magnitudes nearly tie. Even one bit of phase drift
            // can change which signal receives the bias.
            for (rate, width, input) in [
                (48_000., 7, 0.381_820_263_073_520_24),
                (51_419.590_513_424_88, 5, 0.375),
            ] {
                let mut render = |n| {
                    p.reset();
                    let mut l = vec![input; 2 * width];
                    let mut r = vec![-input; 2 * width];
                    for (x, y) in l.chunks_mut(n).zip(r.chunks_mut(n)) {
                        process(&mut p, rate, controls, x, y);
                    }
                    [l, r]
                };
                let split = render(1);
                assert!(split[0].iter().any(|x| x.abs() > 0.05));
                assert_eq!(split, render(width), "{name} at {rate} Hz");
            }
        }
    }
}

#[test]
fn ring_silence_and_dry_mix_keep_the_carrier_and_dither_in_step() {
    for (name, controls) in [
        ("RingModulator", &[1., 1., 1., 1.][..]),
        ("RingModulatorMono", &[1., 1., 1.]),
    ] {
        let mut p = load_small(find(name));
        for process in [Vst3::process, Vst3::process_f32] {
            let mut run = |input, wet| {
                p.reset();
                let mut settings = controls.to_vec();
                *settings.last_mut().unwrap() = wet;
                let mut left = [input; 128];
                let mut right = [0.; 128];
                process(&mut p, 44_100., &settings, &mut left, &mut right);
                assert!(
                    right.iter().all(|x| x.abs() < 1e-7),
                    "{name} excited a silent channel"
                );
                if input == 0. {
                    assert!(left.iter().all(|x| x.abs() < 1e-7));
                }
                if wet == 0. {
                    assert!(left.iter().all(|x| (*x - input).abs() < 1e-6));
                }
                left.fill(0.5);
                right.fill(-0.5);
                process(&mut p, 44_100., controls, &mut left, &mut right);
                [left, right]
            };
            let active = run(0.25, 1.);
            assert!(active[0].iter().any(|x| x.abs() > 0.5));
            assert_eq!(active, run(0., 1.));
            let opened = run(-0.25, 0.);
            // Moving from dry engages the two 1 ms gain ramps. Audio
            // differs through the fade, but the oscillator and both
            // dither sequences must still line up on its final frame.
            assert_ne!(opened[0][0], active[0][0]);
            for (after, expected) in opened.iter().zip(active) {
                assert_eq!(&after[87..], &expected[87..]);
            }
        }
    }
}

#[test]
fn a_square_root_cannot_turn_denormal_noise_into_a_signal() {
    for (name, controls) in [
        ("LRConvolve", &[][..]),
        ("LRConvolve2", &[0.]),
        ("LRConvolve2", &[1.]),
        ("SweetWide", &[0., 0.]),
        ("SweetWide", &[1., 1.]),
        ("SquareRoot", &[1., 1., 1., 1.]),
    ] {
        let mut p = load_small(find(name));
        for render in [Vst3::process, Vst3::process_f32] {
            for side in 0..2 {
                p.reset();
                let mut lanes = [[0.; 128]; 2];
                // A silent channel used to take the positive branch even
                // when the only real signal was in the opposite channel.
                for chunk in lanes[1 - side].as_chunks_mut::<4>().0 {
                    chunk.copy_from_slice(&[1., 0., -1., 0.]);
                }
                let [l, r] = &mut lanes;
                render(&mut p, 44_100., controls, l, r);
                assert!(
                    lanes[side].iter().all(|x| x.abs() < 1e-7),
                    "{name} {controls:?} side {side}"
                );
                if matches!(name, "LRConvolve" | "LRConvolve2") {
                    assert!(lanes[1 - side].iter().all(|x| x.abs() < 1e-7));
                } else {
                    assert!(lanes[1 - side][0] > 0.4);
                    assert!(lanes[1 - side][2] < -0.4);
                }
            }
        }
    }
}

#[test]
fn convolution_retains_the_sign_of_both_inputs() {
    for (name, controls) in [("LRConvolve", &[][..]), ("LRConvolve2", &[1.])] {
        let mut p = load_small(find(name));
        for render in [Vst3::process, Vst3::process_f32] {
            let mut l = [1., 1., -1., -1.];
            let mut r = [0.25, -0.25, 0.25, -0.25];
            render(&mut p, 44_100., controls, &mut l, &mut r);
            for ch in [l, r] {
                for (sample, expected) in ch.into_iter().zip([0.5, -0.5, -0.5, 0.5]) {
                    assert!((sample - expected).abs() < 1e-6, "{name}: {sample}");
                }
            }
        }
    }
}
