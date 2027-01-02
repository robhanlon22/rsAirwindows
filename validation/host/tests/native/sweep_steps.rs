//! Isolate a single automation edit from the effect's own waveform.
//! The two renders have identical history and differ by one Float32
//! step for one event. Compare both sides, including delayed output.
pub(super) use super::adjacent::neighbor_response;
use super::{find, load};
use airwindows_host::Vst3;

const WARM: usize = 8192;

fn input(i: usize) -> [f64; 2] {
    let phase = [(i % 480) as f64 / 480., (i % 320) as f64 / 320. + 0.19];
    phase.map(|p| 0.25 * (std::f64::consts::TAU * p).sin())
}

fn adjacent(name: &str, id: usize, stride: usize, frame: usize, lower: f32, limit: f64) {
    let lag = find(name).latency_at(48_000.) as usize;
    compare(
        name,
        id,
        stride,
        frame,
        [lower, lower.next_up()],
        lag,
        limit,
    );
}

fn compare(
    name: &str,
    id: usize,
    stride: usize,
    frame: usize,
    [lower, upper]: [f32; 2],
    lag: usize,
    limit: f64,
) {
    let d = find(name);
    let event = frame / stride * stride;
    let mut controls: Vec<_> = d.params.iter().map(|p| p.default).collect();
    let mut fx = load(d);
    for process in [Vst3::process, Vst3::process_f32] {
        let mut render = |value| {
            fx.reset();
            let len = WARM + event + stride + lag;
            let (mut l, mut r): (Vec<_>, Vec<_>) =
                (0..len).map(|i| <(f64, f64)>::from(input(i))).unzip();
            controls[id] = 0.;
            process(&mut fx, 48000., &controls, &mut l[..WARM], &mut r[..WARM]);
            for i in (0..=event).step_by(stride) {
                let j = i % 2048;
                controls[id] = if i == event {
                    value
                } else {
                    j.min(2048 - j) as f32 / 1024.
                };
                let start = WARM + i;
                process(
                    &mut fx,
                    48000.,
                    &controls,
                    &mut l[start..start + stride],
                    &mut r[start..start + stride],
                );
            }
            if lag > 0 {
                let j = (event + stride) % 2048;
                controls[id] = j.min(2048 - j) as f32 / 1024.;
                process(
                    &mut fx,
                    48000.,
                    &controls,
                    &mut l[len - lag..],
                    &mut r[len - lag..],
                );
            }
            [l[WARM + frame + lag], r[WARM + frame + lag]]
        };
        let a = render(lower);
        let b = render(upper);
        for (x, y) in a.into_iter().zip(b) {
            assert!(
                (x - y).abs() < limit,
                "{name} {} at {frame} (stride {stride}, {lower:?}): {x} versus {y}",
                d.params[id].name
            );
        }
    }
}

#[test]
fn adding_an_angle_or_guitar_stage_keeps_the_previous_tap_audible() {
    for (name, id, frame, lower) in [
        ("ChimeyGuitar", 6, 2165, 0.113631465),
        ("ChimeyGuitar2", 6, 2200, 0.14800829),
        ("PointyGuitar", 6, 2200, 0.14800829),
        ("PunchyGuitar", 6, 2302, 0.24750118),
        ("AngleEQ", 4, 2200, 0.14800829),
        ("AngleEQ", 3, 2049, 1.7196315e-16),
    ] {
        adjacent(name, id, 1, frame, lower, 0.025);
    }
    adjacent("ChimeyGuitar", 0, 32, 2818, 0.7416198, 0.025);
    adjacent("ChimeyGuitar2", 7, 32, 2498, 0.42840233, 0.025);
    // PointyDeluxe's final clipper delays the edited frame by one.
    for name in ["PointyDeluxe", "PunchyDeluxe"] {
        for id in 0..10 {
            adjacent(name, id, 1, 2878, 0.80991733, 0.01);
        }
    }
}

#[test]
fn guitar_compression_and_drive_join_the_two_sides_of_each_stage_boundary() {
    for (name, edge, near, split) in [
        ("ChimeyGuitar", 0.5, 0.5_f32.next_down(), false),
        ("ChimeyGuitar2", 1., 1_f32.next_down(), false),
        // 13 = 20 * compression^3
        (
            "ChimeyGuitar2",
            0.86623913,
            0.86623913_f32.next_down(),
            false,
        ),
        // 15 and 16 = 10 * (drive + 0.618...)
        ("PunchyGuitar", 0.881966, 0.881966_f32.next_up(), false),
        ("PointyGuitar", 0.981966, 0.981966_f32.next_down(), false),
        // 15 = 11 * sqrt(2 * strongest band)
        ("PointyDeluxe", 0.92975205, 0.92975205_f32.next_up(), true),
        ("PunchyDeluxe", 0.92975205, 0.92975205_f32.next_up(), true),
    ] {
        neighbor_response(name, 0, edge, near, split);
    }
}

#[test]
fn slope_and_polarity_changes_blend_the_compensated_outputs() {
    for stride in [1, 32] {
        let [sub, creature, angle] = if stride == 1 {
            [363, 178, 2113]
        } else {
            [384, 2240, 2144]
        };
        adjacent("SubTight", 1, stride, sub, 0.35355338, 0.012);
        // The first new tap enters at Depth² × 32 × sqrt(rate/44100) = 1.
        let edge = (1. / (32. * (48_000_f64 / 44_100.).sqrt())).sqrt();
        let lower = if f64::from(edge as f32) <= edge {
            edge as f32
        } else {
            (edge as f32).next_down()
        };
        compare(
            "Creature",
            1,
            stride,
            creature,
            [lower, lower.next_up()],
            find("Creature").latency_at(48000.) as usize,
            0.01,
        );
        adjacent("AngleFilter", 3, stride, angle, 0.0625, 0.01);
    }
}

#[test]
fn zoom_joins_both_sides_of_every_hidden_order_change() {
    for i in 1..8 {
        let edge = i as f32 / 8.;
        let near = if edge < 0.5 {
            edge.next_down()
        } else {
            edge.next_up()
        };
        neighbor_response("Zoom", 0, edge, near, true);
    }
}

#[test]
fn an_order_change_blends_both_waveshapers() {
    adjacent("Zoom", 0, 1, 3200, 0.875, 0.004);
    for stride in [1, 32] {
        let [soft, tube, tube2] = if stride == 1 {
            [86, 2868, 2959]
        } else {
            [96, 2880, 2976]
        };
        adjacent("Hypersoft", 1, stride, soft, 0.08333333, 0.004);
        adjacent("Tube", 0, stride, tube, 0.79999995, 0.004);
        adjacent("Tube2", 1, stride, tube2, 0.88888884, 0.004);
    }
}

#[test]
fn monitor_and_head_bump_changes_fade_through_zero() {
    // Compare both a single representation step and a normal knob
    // increment. The tape clipper delays this edit by one frame.
    for name in ["ToTape7", "ToTape8", "ToTape7Mono", "ToTape8Mono"] {
        for hi in [0_f32.next_up(), 1. / 1024.] {
            compare(name, 6, 1, 2048, [0., hi], 1, 0.002);
        }
    }
    adjacent("Calibre", 1, 32, 2080, 0., 0.001);
    for (name, id) in [("DeNoise", 7), ("DeCrackle", 4)] {
        adjacent(name, id, 1, 1, 0., 0.006);
        compare(name, id, 1, 1, [0., 1. / 1024.], 0, 0.006);
    }
}

#[test]
fn integral_bezier_periods_join_both_sides_of_the_wrap() {
    for edge in [0.25_f32, 0.5, 0.75] {
        for near in [edge.next_down(), edge.next_up()] {
            neighbor_response("ZAcidLowpass", 0, edge, near, false);
        }
    }
}

#[test]
fn both_ends_of_a_filter_fade_track_tiny_cutoff_edits() {
    for split in [false, true] {
        for id in 0..2 {
            neighbor_response("BiquadHiLo", id, 0., f32::MIN_POSITIVE, split);
        }
        neighbor_response("Cabs2", 0, 1., 1_f32.next_down(), split);
        neighbor_response("Cabs2", 1, 0., f32::MIN_POSITIVE, split);
    }
}

#[test]
fn distributed_biquad_cuts_fade_their_own_dry_input() {
    for name in [
        "BiquadHiLo",
        "ConsoleXChannel",
        "ConsoleXPre",
        "ConsoleXBuss",
        "ConsoleHBuss",
    ] {
        let high = if name == "ConsoleHBuss" { 5 } else { 0 };
        adjacent(name, high, 1, 2048, 0., 0.012);
        compare(name, high, 1, 2048, [0., 1. / 1024.], 0, 0.012);
        if name != "ConsoleHBuss" {
            let frame = if name == "ConsoleXBuss" { 2049 } else { 1 };
            compare(name, 1, 1, frame, [0., 1. / 1024.], 1, 0.012);
        }
    }
}

#[test]
fn speaker_cuts_leave_bypass_continuously() {
    for (name, high) in [
        ("Cabs2", 1),
        ("ConsoleX2Channel", 15),
        ("ConsoleX2Pre", 15),
        ("ConsoleHChannel", 23),
        ("ConsoleHPre", 23),
    ] {
        for stride in [1, 32] {
            compare(name, high, stride, 2048, [0., 1. / 1024.], 0, 0.01);
            adjacent(name, high, stride, 2048, 0., 0.01);
            compare(name, high - 1, stride, 1024, [1023. / 1024., 1.], 0, 0.01);
        }
    }
}

#[test]
fn channel_strip_cuts_ramp_past_the_engage_threshold() {
    for stride in [1, 32] {
        for name in ["EQ", "CStrip"] {
            adjacent(
                name,
                6,
                stride,
                if stride == 1 { 2046 } else { 2048 },
                0.0025237722,
                0.01,
            );
            compare(name, 3, stride, 1024, [1023. / 1024., 1.], 0, 0.01);
        }
        for (name, id) in [("CStrip2", 6), ("Density3", 1)] {
            compare(name, id, stride, 2048, [0., 1. / 1024.], 0, 0.01);
            adjacent(name, id, stride, 2048, 0., 0.01);
        }
    }
}

#[test]
fn echo_levels_and_smoothed_delay_edits_cannot_splice_the_recording() {
    let strip: Vec<_> = find("CStrip").params.iter().map(|p| p.default).collect();
    for rate in [44100., 48000., 96000.] {
        repeated_sweep("CStrip", &[10], &strip, 0.012, rate);
        repeated_sweep(
            "PurestEcho",
            &[1, 2, 3, 4],
            &[0.7, 1., 0.3, 0.25, 0.5],
            0.015,
            rate,
        );
        repeated_sweep(
            "Vibrato",
            &[0, 1, 2, 3, 4],
            &[0.3, 0.45, 0.4, 0.3, 1.],
            0.022,
            rate,
        );
        repeated_sweep("ADT", &[1, 3], &[1., 0.5, 0.9, 0.4, 0.5, 0.5], 0.018, rate);
    }
}

#[test]
fn sample_delay_edits_do_not_splice_the_two_taps() {
    adjacent("SampleUndelay", 0, 32, 1856, 0.20499998, 0.006);
    compare("SampleDelay", 0, 32, 3232, [0.875, 0.84375], 0, 0.006);
    for name in ["SampleDelay", "SampleUndelay"] {
        for process in [Vst3::process, Vst3::process_f32] {
            let mut fx = load(find(name));
            for rate in [44100usize, 48000, 96000, 192000] {
                fx.reset();
                let hold = rate / 10;
                let mut left = vec![0.25; hold + rate / 100];
                left[hold..].fill(-0.25);
                let mut right = left.clone();
                // Fill the whole line, then switch from zero to 100 ms.
                process(
                    &mut fx,
                    rate as f64,
                    &[0., 0., 0., 1.],
                    &mut left[..hold],
                    &mut right[..hold],
                );
                for (l, r) in left[hold..]
                    .chunks_mut(13)
                    .zip(right[hold..].chunks_mut(13))
                {
                    process(&mut fx, rate as f64, &[1., 0., 0., 1.], l, r);
                }
                for (i, x) in left[hold..].iter().enumerate() {
                    let mix = ((i + 1) as f64 * 500. / rate as f64).min(1.);
                    let expected = 0.5 * mix - 0.25;
                    assert!(
                        (x - expected).abs() < 1e-6,
                        "{name} at {rate} Hz, sample {i} gave {x}"
                    );
                }
            }
        }
    }
}

#[test]
fn gain_edits_have_a_bounded_contribution_at_the_block_edge() {
    for (name, id) in [
        ("BussColors4", 2),
        ("EveryTrim", 4),
        ("HermeTrim", 4),
        ("IronOxideClassic", 2),
        ("IronOxideClassic2", 2),
        ("IronOxide5", 5),
    ] {
        let lag = find(name).latency_at(48000.) as usize;
        compare(name, id, 32, 1056, [1., 31. / 32.], lag, 0.01);
    }
    let lag = find("BussColors4").latency_at(48000.) as usize;
    compare("BussColors4", 0, 32, 160, [0., 1. / 7.], lag, 0.006);
}

#[test]
fn both_stone_fire_trims_follow_the_reported_delay() {
    let name = "StoneFireComp";
    for stride in [1, 32] {
        let triangle = |i: usize| i.min(2048 - i) as f32 / 1024.;
        for control in [3, 7] {
            compare(
                name,
                control,
                stride,
                1056,
                [triangle(1056 - stride), triangle(1056)],
                find(name).latency_at(48000.) as usize,
                0.003,
            );
        }
    }
}

#[test]
fn continuous_knobs_do_not_step_through_the_transfer_curve() {
    // These 1/32 moves produced 0.05 to 1.00 of additional output
    // on the first frame, relative to withholding just that edit.
    for (name, control, frame) in [
        ("Fracture", 0, 1600),
        ("HardVacuum", 0, 1056),
        ("uLawEncode", 0, 2080),
        ("PointyDeluxe2", 0, 2816),
        ("SmoothEQ2", 3, 3104),
        ("Srsly2", 1, 960),
        ("Logical4", 3, 1056),
        ("Pressure4Mono", 0, 1024),
        ("StoneFireComp", 7, 1056),
        ("Dirt", 1, 2048),
        ("YNotch", 2, 2048),
        ("ZLowpass2", 3, 1600),
        ("BitGlitter", 2, 1024),
        ("Texturize", 2, 1056),
        ("ADT", 0, 3936),
    ] {
        let step = |i: usize| {
            let t = i % 2048;
            t.min(2048 - t) as f32 / 1024.
        };
        compare(
            name,
            control,
            32,
            frame,
            [step(frame - 32), step(frame)],
            0,
            0.003,
        );
    }
}

#[test]
fn pan_and_drive_steps_keep_a_continuous_output() {
    for (name, id, frame, lower) in [
        ("Console0Buss", 0, 2970, 0.9),
        ("Console0Channel", 0, 2970, 0.9),
        ("Console0Buss", 1, 3456, 0.625),
        ("Console0Channel", 1, 3456, 0.625),
        ("ConsoleLAChannel", 3, 3456, 0.625),
        ("ConsoleMCChannel", 4, 2689, 0.625),
        ("ConsoleMDChannel", 4, 3456, 0.625),
        ("Inflamer", 0, 3175, 0.9),
        ("Inflamer", 1, 3713, 0.37499997),
        ("Balanced", 0, 1025, 1_f32.next_down()),
    ] {
        adjacent(name, id, 1, frame, lower, 0.005);
    }
}

#[test]
fn bit_shift_selects_only_exact_powers_of_two_from_the_first_sample() {
    let mut fx = load(find("BitShiftGain"));
    for process in [Vst3::process, Vst3::process_f32] {
        for rate in [44100., 48000., 96000., 192000.] {
            fx.reset();
            for shift in (0..=32).chain((0..32).rev()) {
                let mut l = [1. / 65536.; 7];
                let mut r = l.map(|x| -x);
                process(&mut fx, rate, &[shift as f32 / 32.], &mut l, &mut r);
                for (x, y) in l.into_iter().zip(r) {
                    assert_eq!(x, -y);
                    assert_eq!(x, 2_f64.powi(shift - 32));
                }
            }
        }
    }
}

#[test]
fn depth_fades_the_recording_as_well_as_the_monitor() {
    for name in ["MV", "MV2"] {
        adjacent(name, 0, 1, 2086, 3.7037034e-2, 0.006);
        adjacent(name, 0, 32, 64, 3.7037034e-2, 0.006);
        // The original jump can also be recorded at the head of the
        // all-pass and emerge more than 2,000 frames after the edit.
        let mut fx = load(find(name));
        for process in [Vst3::process, Vst3::process_f32] {
            for stride in [1, 32] {
                fx.reset();
                let (mut l, mut r): (Vec<_>, Vec<_>) = (0..WARM + 4096)
                    .map(|i| <(f64, f64)>::from(input(i)))
                    .unzip();
                let mut p = [0., 0.5, 0.5, 1., 1.];
                process(&mut fx, 48000., &p, &mut l[..WARM], &mut r[..WARM]);
                for i in (0..4096).step_by(stride) {
                    let j = i % 2048;
                    p[0] = j.min(2048 - j) as f32 / 1024.;
                    let a = WARM + i;
                    process(
                        &mut fx,
                        48000.,
                        &p,
                        &mut l[a..a + stride],
                        &mut r[a..a + stride],
                    );
                }
                for side in [l, r] {
                    let step = side[WARM..]
                        .windows(2)
                        .map(|w| (w[1] - w[0]).abs())
                        .fold(0., f64::max);
                    assert!(step < 0.01, "{name}, stride {stride}, step {step}");
                }
            }
        }
    }
}

#[test]
fn bright_ambience_edits_blend_the_complete_cluster() {
    for (name, id, stride, frame, lower) in [
        ("BrightAmbience2", 1, 1, 2002, 4.5643546e-2_f32),
        ("BrightAmbience2", 0, 32, 1856, 1.9364916e-1),
        ("BrightAmbience2", 1, 32, 2176, 1.118034e-1),
        ("BrightAmbience3", 0, 32, 96, 8.999999e-2),
        ("BrightAmbience3", 1, 32, 3072, 9.9071664e-1),
    ] {
        // Check through the first fresh wet sample as well as the edit.
        for lag in 0..=3 {
            compare(
                name,
                id,
                stride,
                frame,
                [lower, lower.next_up()],
                lag,
                0.012,
            );
        }
    }
}

#[test]
fn retuned_prime_taps_and_moving_heads_overlap() {
    for name in ["StarChild", "StarChild2"] {
        for lag in 0..=5 {
            let low = 1.3867505e-1_f32;
            compare(name, 1, 32, 3968, [low, low.next_up()], lag, 0.012);
            compare(name, 0, 32, 3904, [0.21875, 0.1875], lag, 0.012);
        }
    }
    adjacent("Ensemble", 0, 1, 1913, 1.3260868e-1, 0.012);
    adjacent("Ensemble", 0, 32, 1920, 1.3260868e-1, 0.012);
    for name in ["Chorus", "ChorusEnsemble"] {
        compare(name, 1, 32, 2784, [0.6875, 0.71875], 0, 0.012);
        compare(name, 1, 1, 1037, [0.98828125, 0.9873047], 0, 0.012);
    }
}

#[test]
fn changing_size_preserves_the_in_flight_reflections() {
    for (name, id, stride, frame, low) in [
        ("Chamber", 0, 32, 3670, 4.376859e-1_f32),
        ("Chamber2", 0, 1, 3946, 1.473625e-1),
        ("Chamber2", 0, 32, 3968, 1.4893377e-1),
        ("Chamber2", 2, 1, 2696, 6.3217616e-1),
        ("Galactic3", 4, 32, 1891, 1.8154292e-1),
        ("Verbity", 0, 1, 1537, 4.9927652e-1),
        ("Verbity", 0, 32, 1540, 5.0033784e-1),
    ] {
        for lag in 0..=3 {
            compare(name, id, stride, frame, [low, low.next_up()], lag, 0.012);
        }
    }
}

#[test]
fn repeated_chamber_edits_cannot_splice_an_earlier_recording() {
    // A long preroll removes the initial attack. A single sweep can
    // finish before the read reaches a cut made on a previous lap.
    room_sweep("Chamber2", &[0, 2], &[0.34, 0., 0.28, 1.], 0.02);
}

#[test]
fn galactic2_one_frame_edits_do_not_switch_all_filters_or_the_mix_at_once() {
    let mut fx = load(find("Galactic2"));
    for render in [Vst3::process, Vst3::process_f32] {
        for rate in [44100usize, 48000, 88200, 96000, 176400, 192000] {
            let hz = rate as f64;
            let warm = rate / 10 * 18 + 17;
            let source = [(5070., 0.25), (7123., 0.)].map(|(frequency, phase)| {
                (0..warm + rate / 20)
                    .map(|i| {
                        0.25 * (std::f64::consts::TAU * (i as f64 * frequency / hz + phase)).sin()
                    })
                    .collect::<Vec<_>>()
            });
            let start = [1., 0.5, 0., 1.];
            let mut probe = |target: [f32; 4]| {
                fx.reset();
                let [mut l, mut r] = source.clone();
                for (a, b) in l[..warm].chunks_mut(512).zip(r[..warm].chunks_mut(512)) {
                    render(&mut fx, hz, &start, a, b);
                }
                render(
                    &mut fx,
                    hz,
                    &target,
                    &mut l[warm..=warm],
                    &mut r[warm..=warm],
                );
                for (a, b) in l[warm + 1..]
                    .chunks_mut(512)
                    .zip(r[warm + 1..].chunks_mut(512))
                {
                    render(&mut fx, hz, &target, a, b);
                }
                [l.split_off(warm), r.split_off(warm)]
            };
            let held = probe(start);
            for (param, to) in [(2, 1.), (3, 0.)] {
                let mut target = start;
                target[param] = to;
                let moved = probe(target);
                let diff = |i: usize| {
                    (0..2)
                        .map(|ch| (held[ch][i] - moved[ch][i]).abs())
                        .fold(0., f64::max)
                };
                assert!(
                    diff(0) < 0.003,
                    "{hz} Hz, parameter {param}, first step {}",
                    diff(0)
                );
                assert!(
                    (rate / 200..rate / 20).map(diff).fold(0., f64::max) > 0.1,
                    "{hz} Hz, parameter {param} did not change"
                );
            }
        }
    }
}

#[test]
fn stage_position_moves_even_when_the_input_never_goes_quiet() {
    for name in ["kCyberCity", "kRockstar", "kRockstar2"] {
        let mut fx = load(find(name));
        for render in [Vst3::process, Vst3::process_f32] {
            let mut probe = |target| {
                fx.reset();
                let mut controls: Vec<_> = find(name).params.iter().map(|p| p.default).collect();
                *controls.last_mut().unwrap() = 1.;
                controls[1] = 1.;
                // Quadrature keeps the sum of absolute amplitudes above
                // the old 0.06125 threshold even at a zero crossing.
                let (mut l, mut r): (Vec<_>, Vec<_>) = (0..32768)
                    .map(|i| {
                        let (a, b) =
                            (std::f64::consts::TAU * f64::from(i) * 150. / 44100.).sin_cos();
                        (0.25 * a, 0.25 * b)
                    })
                    .unzip();
                for (i, (left, right)) in l.chunks_mut(512).zip(r.chunks_mut(512)).enumerate() {
                    if i == 32 {
                        controls[1] = target;
                    }
                    render(&mut fx, 44100., &controls, left, right);
                }
                l.split_off(16384)
            };
            let held = probe(1.);
            let moved = probe(0.);
            let difference = |frames: usize| {
                (0..frames)
                    .map(|i| (held[i] - moved[i]).abs())
                    .fold(0., f64::max)
            };
            assert!(difference(4) < 0.003, "{name} cut to a new recording");
            assert!(difference(moved.len()) > 0.1, "{name} ignored Position");
        }
    }
}

#[test]
fn room_and_internal_rate_sweeps_cannot_cut_a_later_lap() {
    for (name, param, limit) in [
        ("kRockstar2", 3, 0.006),
        ("kCyberCity", 1, 0.033),
        ("kRockstar", 1, 0.028),
        ("kRockstar2", 1, 0.015),
        ("TapeDelay2", 2, 0.01),
        ("PitchDelay", 4, 0.012),
        ("Doublelay", 1, 0.01),
        ("Doublelay", 2, 0.01),
        // The first derivative reaches 0.044 on a smooth rising lobe.
        // Check its curvature separately below for a single-frame edge.
        ("kPlateA", 3, 0.045),
        ("kPlateB", 3, 0.033),
        ("kPlateC", 3, 0.029),
        ("kPlateD", 3, 0.044),
        ("kAlienSpaceship", 4, 0.015),
        ("kGuitarHall2", 4, 0.02),
        ("kCathedral5", 4, 0.015),
        ("kStation", 4, 0.015),
        ("kWoodRoom", 4, 0.025),
        ("CreamCoat", 0, 0.02),
        ("ClearCoat", 0, 0.01),
        ("CrunchCoat", 0, 0.01),
        ("CansAW", 0, 0.02),
        ("Cans", 0, 0.02),
        ("Cans", 1, 0.02),
        ("Echojam", 0, 0.02),
        ("WoodenChest", 0, 0.02),
        ("WoodenBox", 0, 0.025),
        // Bound the steep opening lobes separately from subsequent laps.
        ("Infinity", 2, 0.017),
        ("Infinity2", 1, 0.026),
        ("MatrixVerb", 4, 0.025),
        ("Reverb", 0, 0.01),
        ("NonlinearSpace", 0, 0.025),
    ] {
        let mut controls: Vec<_> = find(name).params.iter().map(|p| p.default).collect();
        *controls.last_mut().unwrap() = 1.;
        room_sweep(name, &[param], &controls, limit);
    }
}

fn room_sweep(name: &str, parameters: &[usize], controls: &[f32], limit: f64) {
    repeated_sweep(name, parameters, controls, limit, 48000.);
}

#[test]
fn upper_band_controls_have_no_jump_at_the_compensated_edit() {
    for (name, n) in [
        ("Acceleration", 2),
        ("Acceleration2", 2),
        ("Air3", 2),
        ("Air4", 4),
        ("Smooth", 3),
        ("ToVinyl4", 4),
    ] {
        let lag = find(name).latency_at(48000.) as usize;
        for id in 0..n {
            compare(name, id, 32, 704, [21. / 32., 22. / 32.], lag, 0.005);
        }
    }
}

#[test]
fn retuning_a_short_fir_blends_the_entire_window() {
    for rate in [44100., 48000., 96000.] {
        for (name, ids, limit) in [
            ("ResEQ2", &[0, 1][..], 0.01),
            ("ToneSlant", &[0, 1], 0.013),
            ("ConsoleMCChannel", &[1, 2], 0.012),
            ("ConsoleMDChannel", &[1, 2], 0.012),
        ] {
            let settings: Vec<_> = find(name).params.iter().map(|p| p.default).collect();
            repeated_sweep(name, ids, &settings, limit, rate);
        }
    }
}

#[test]
fn hiss_turns_do_not_switch_air_discontinuously() {
    for hz in [44100., 48000.] {
        repeated_sweep("Air2", &[0, 2, 4], &[0.8, 0.5, 0.85, 0., 1.], 0.009, hz);
        repeated_sweep(
            "Energy2",
            &[0, 2, 8],
            &[0.8, 0.5, 0.85, 0.5, 0.5, 0.5, 0.5, 0.5, 1.],
            0.009,
            hz,
        );
    }
}

#[test]
fn tape_trim_steps_and_bypass_reversals_are_continuous() {
    for name in [
        "ConsoleHChannel",
        "ConsoleHPre",
        "ConsoleX2Channel",
        "ConsoleX2Pre",
    ] {
        let settings: Vec<_> = find(name).params.iter().map(|p| p.default).collect();
        for rate in [44100., 96000.] {
            repeated_sweep(name, &[0, 1], &settings, 0.04, rate);
        }
    }
}

#[test]
fn cabinet_switches_and_stereo_depth_overlap_live_histories() {
    for rate in [44100., 96000.] {
        for (name, parameters, limit) in [
            ("Cabs", &[0, 1, 2, 4, 5][..], 0.018),
            ("StereoChorus", &[0, 1], 0.019),
            ("StereoEnsemble", &[0, 1], 0.046),
        ] {
            let p: Vec<_> = find(name).params.iter().map(|p| p.default).collect();
            repeated_sweep(name, parameters, &p, limit, rate);
        }
    }
}

#[test]
fn moving_tape_heads_and_repeated_bias_edits_remain_continuous() {
    for rate in [44_100., 96_000.] {
        for (name, parameters, limit) in [
            ("ToTape5", &[2, 3][..], 0.033),
            ("ToTape6", &[0, 4], 0.038),
            ("Flutter", &[0], 0.018),
            ("Flutter2", &[0, 1], 0.019),
            ("ToTape7", &[5], 0.022),
            ("ToTape8", &[5], 0.022),
            ("ToTape9", &[5], 0.022),
        ] {
            let p: Vec<_> = find(name).params.iter().map(|p| p.default).collect();
            repeated_sweep(name, parameters, &p, limit, rate);
        }
    }
}

fn repeated_sweep(name: &str, parameters: &[usize], controls: &[f32], limit: f64, hz: f64) {
    let mut fx = load(find(name));
    let lead = 48000;
    for process in [Vst3::process, Vst3::process_f32] {
        for &param in parameters {
            for stride in [1, 32] {
                fx.reset();
                let (mut left, mut right): (Vec<_>, Vec<_>) = (0..lead + 40960)
                    .map(|i| <(f64, f64)>::from(input(i)))
                    .unzip();
                let mut p = controls.to_vec();
                p[param] = 0.;
                for (l, r) in left[..lead]
                    .chunks_mut(512)
                    .zip(right[..lead].chunks_mut(512))
                {
                    process(&mut fx, hz, &p, l, r);
                }
                for i in (0..40960).step_by(stride) {
                    let k = i % 2048;
                    p[param] = k.min(2048 - k) as f32 / 1024.;
                    let j = lead + i;
                    process(
                        &mut fx,
                        hz,
                        &p,
                        &mut left[j..j + stride],
                        &mut right[j..j + stride],
                    );
                }
                for out in [left, right] {
                    let sweep = &out[lead..];
                    if matches!(name, "kPlateA" | "Infinity" | "Infinity2") {
                        let jump = sweep
                            .windows(3)
                            .map(|x| (x[0] + x[2] - 2. * x[1]).abs())
                            .fold(0., f64::max);
                        assert!(
                            jump < if name == "Infinity" { 0.01 } else { 0.008 },
                            "{name} control {param}, stride {stride}, slope change {jump}"
                        );
                    }
                    let check_step = |samples: &[f64], bound: f64| {
                        let step = samples
                            .windows(2)
                            .map(|w| (w[0] - w[1]).abs())
                            .fold(0., f64::max);
                        assert!(
                            step < bound,
                            "{name} control {param}, stride {stride}, step {step}"
                        );
                    };
                    check_step(sweep, limit);
                    // At minimum Size the unedited return already rises by
                    // 0.02527 at frame 12 in Infinity2. Infinity reaches
                    // 0.01680 at 139. Include the boundary of the next lap.
                    if matches!(name, "Infinity" | "Infinity2") {
                        check_step(&sweep[2047..], 0.015);
                    }
                }
            }
        }
    }
}

#[test]
fn frequency_gates_open_on_the_trigger_frame_without_erasing_the_tail() {
    for name in ["Gatelope", "Gatelinked"] {
        adjacent(name, 0, 1, 1539, 0.4974061, 0.012);
        adjacent(name, 0, 32, 1568, 0.48212457, 0.012);
        let mut fx = load(find(name));
        for rate in [44100., 48000., 88200., 96000., 176400., 192000.] {
            for process in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                let len = (rate * 0.2) as usize;
                let mut l = vec![0.25; len];
                let mut r = vec![-0.125; len];
                process(&mut fx, rate, &[1., 0., 0., 1., 1.], &mut l, &mut r);
                assert!(l[len - 1].abs() < 1e-5);
                l.fill(0.25);
                r.fill(-0.125);
                let transition = (rate * 0.0005).ceil() as usize;
                for i in 0..=transition {
                    process(
                        &mut fx,
                        rate,
                        &[0.4, 0., 0., 1., 1.],
                        &mut l[i..=i],
                        &mut r[i..=i],
                    );
                    let gain = ((i + 1) as f64 * 2000. / rate).min(1.);
                    assert!((l[i] - 0.25 * gain).abs() < 1e-5);
                    assert!((r[i] + 0.125 * gain).abs() < 1e-5);
                }
            }
        }
    }
}

#[test]
fn a_fractional_capture_can_move_across_a_host_frame() {
    for name in ["DeRez", "DeRez2"] {
        // Check the old boundary and the steepest edge after retiming.
        adjacent(name, 0, 32, 430, 0.40354413, 1e-5);
        adjacent(name, 0, 32, 543, 0.49218747, 1e-5);
    }
}

#[test]
fn pitch_nasty_overlaps_adjacent_grain_lengths() {
    adjacent("PitchNasty", 2, 32, 2483, 0.40277776, 0.025);
}

#[test]
fn a_room_filter_edit_keeps_both_sides_of_the_current_interval() {
    for name in ["VerbThic", "VerbTiny"] {
        adjacent(name, 2, 32, 2821, 0.7377111, 1e-5);
        compare(name, 2, 32, 2821, [0.71875, 0.75], 0, 0.005);
    }
}

#[test]
fn capture_subdivisions_and_short_bypass_reversals_keep_the_clock_continuous() {
    adjacent("DeRez4", 0, 32, 835, 0.798969, 1e-5);
    compare("DeRez5", 1, 32, 1057, [0.96875, 1.], 0, 0.01);
}

#[test]
fn coat_changes_follow_the_old_return_until_it_is_silent() {
    // A high-Sustain allpass can have sharp steps on its own. Compare
    // each sample against an identical performance with the knob held.
    const LEAD: usize = 48_000 + 64;
    for (name, rate) in [
        ("CloudCoat", 48000.),
        ("ClearCoat", 48000.),
        ("CreamCoat", 48000.),
        ("CrunchCoat", 44100.),
        ("CrunchCoat", 48000.),
    ] {
        let descriptor = find(name);
        let mut fx = load(descriptor);
        let lag = descriptor.latency_at(rate) as usize;
        let fade = (rate / 500.).ceil() as usize;
        for process in [Vst3::process, Vst3::process_f32] {
            let mut run = |pattern: f32| {
                fx.reset();
                let mut knobs: Vec<_> = descriptor.params.iter().map(|p| p.default).collect();
                knobs[0] = 0.;
                *knobs.last_mut().unwrap() = 1.;
                let (mut l, mut r): (Vec<_>, Vec<_>) = (0..LEAD + lag + fade)
                    .map(|i| <(f64, f64)>::from(input(i)))
                    .unzip();
                for (x, y) in l[..LEAD].chunks_mut(512).zip(r[..LEAD].chunks_mut(512)) {
                    process(&mut fx, rate, &knobs, x, y);
                }
                knobs[0] = pattern;
                process(&mut fx, rate, &knobs, &mut l[LEAD..], &mut r[LEAD..]);
                [l, r]
            };
            let held = run(0.);
            for (a, b) in held.into_iter().zip(run(1. / 16.)) {
                let peak = a[LEAD..].iter().copied().map(f64::abs).fold(0., f64::max);
                assert!(peak > 0.001, "{name} needs a live return");
                // A clocked return fades on the design grid. Between
                // knots allow a single design step for reconstruction.
                let tolerance = if lag == 0 { 3e-7 } else { peak * 500. / 44100. };
                for i in 0..fade {
                    let k = LEAD + lag + i;
                    let expected = a[k] * (1. - (i + 1) as f64 * 500. / rate).max(0.);
                    assert!(
                        (b[k] - expected).abs() < tolerance,
                        "{name} at {rate}, frame {i}: {} vs {expected}, peak={peak}",
                        b[k]
                    );
                }
            }
        }
    }
}

#[test]
fn crossing_the_isolator_bypass_and_shelf_knee_avoids_a_single_frame_jump() {
    // Visit the exact open endpoint for one frame and one 32-frame
    // interval. The dry gain must not replace a shifted waveform at once.
    for (name, limit) in [("Isolator2", 0.04), ("Baxandall2", 0.035)] {
        let parameters: Vec<_> = find(name).params.iter().map(|p| p.default).collect();
        repeated_sweep(name, &[0], &parameters, limit, 48_000.);
    }
}

#[test]
fn region_depth_reaches_zero_without_bypassing_the_fade() {
    for name in ["XRegion", "ZRegion", "ZRegion2"] {
        let mut fx = load(find(name));
        for process in [Vst3::process, Vst3::process_f32] {
            let [zero, near] = [0., f32::EPSILON].map(|depth| {
                fx.reset();
                let mut l = std::array::from_fn::<_, 1024, _>(|i| (0.34 * i as f64).sin() * 0.35);
                let mut r = l.map(|x| -x);
                let mut p = [0.57, 0.87, 0.75, 1., 0.91];
                process(&mut fx, 48_000., &p, &mut l[..640], &mut r[..640]);
                p[3] = depth;
                process(&mut fx, 48_000., &p, &mut l[640..], &mut r[640..]);
                l
            });
            let peak = zero
                .iter()
                .zip(near)
                .map(|(a, b)| (a - b).abs())
                .fold(0., f64::max);
            assert!(peak < 1e-4, "{name} change at zero depth {peak}");
        }
    }
}

#[test]
fn x_cutoff_sweeps_smooth_steps_between_submitted_values() {
    for (name, limit) in [
        ("XLowpass", 0.012),
        ("XHighpass", 0.007),
        ("XBandpass", 0.012),
        ("XNotch", 0.008),
        ("XRegion", 0.013),
    ] {
        let controls: Vec<_> = find(name).params.iter().map(|p| p.default).collect();
        repeated_sweep(name, &[1], &controls, limit, 48000.);
        if name == "XRegion" {
            repeated_sweep(name, &[2, 3], &controls, 0.011, 48000.);
        }
    }
}

#[test]
fn overheads_measures_the_waveform_without_detecting_its_own_trim() {
    let mut fx = load(find("Overheads"));
    for hz in [44100., 48000., 96000., 192000.] {
        for process in [Vst3::process, Vst3::process_f32] {
            fx.reset();
            process(
                &mut fx,
                hz,
                &[0., 1., 1.],
                &mut [0.125; 512],
                &mut [-0.125; 512],
            );
            // Include both converter delay and the full two ms ramp at 192 kHz.
            let (mut left, mut right) = (vec![0.125; 1024], vec![-0.125; 1024]);
            process(&mut fx, hz, &[1., 1., 1.], &mut left, &mut right);
            for (side, sign) in [(left, 1.), (right, -1.)] {
                let mut previous = 0.125;
                for value in side {
                    let step = value * sign - previous;
                    // Consecutive single-precision dither draws can
                    // move in opposite directions as gain settles.
                    assert!(
                        (-2. * f64::from(f32::EPSILON)..0.01).contains(&step),
                        "{hz} Hz, {step}"
                    );
                    previous = value * sign;
                }
                assert!((previous - 0.5).abs() < 1e-7);
            }
        }
    }
    // The periodic detector has sharp peaks at static settings too.
    // The original automation produced a 0.425 step on this passage.
    repeated_sweep("Overheads", &[0], &[0., 0.5, 1.], 0.065, 48000.);
}

#[test]
fn a_bypass_edit_cannot_splice_the_two_sides_of_a_rate_converter() {
    // At 48 kHz, a one-event excursion from zero would reappear on
    // the far side of AngleFilter's interpolation window.
    let name = "AngleFilter";
    let mut fx = load(find(name));
    let p: Vec<_> = find(name).params.iter().map(|p| p.default).collect();
    fx.process(48000., &p, &mut [0.; 1], &mut [0.; 1]);
    let delay = fx.latency() as usize;
    assert!(delay > 0);
    for lag in delay - 3..=delay + 3 {
        compare(name, 3, 1, 1, [0., 0_f32.next_up()], lag, 0.009);
    }
}

#[test]
fn a_native_hi_lo_bypass_edit_cannot_splice_the_response() {
    // The native HiLo still fades a one-frame endpoint edit, but no
    // converter can replay it later.
    assert_eq!(find("BiquadHiLo").latency_at(48_000.), 0);
    compare("BiquadHiLo", 1, 1, 2048, [0., 0_f32.next_up()], 0, 0.009);
}

#[test]
fn biquad_plus_type_changes_fade_and_settle_at_the_requested_response() {
    let name = "BiquadPlus";
    // The notch's direct term used to add a 0.228 step in either direction.
    let lag = find(name).latency_at(48_000.) as usize;
    compare(name, 0, 1, 1280, [0.75097656, 0.75], lag, 0.003);
    compare(name, 0, 32, 800, [0.75, 0.78125], lag, 0.003);
    let p: Vec<_> = find(name).params.iter().map(|p| p.default).collect();
    repeated_sweep(name, &[0], &p, 0.01, 48000.);

    let mut fx = load(find(name));
    for rate in [44100., 48000., 96000., 192000.] {
        for process in [Vst3::process, Vst3::process_f32] {
            for mode in [0., 0.33, 0.67, 1.] {
                let mut render = |edits: bool| {
                    fx.reset();
                    let (mut left, mut right): (Vec<_>, Vec<_>) =
                        (0..4096).map(|i| <(f64, f64)>::from(input(i))).unzip();
                    // Reverse and redirect within one 2 ms transition.
                    for (first, end, control) in [
                        (0, 256, 0.),
                        (256, 280, 1.),
                        (280, 293, 0.),
                        (293, 4096, mode),
                    ] {
                        let p = [if edits { control } else { mode }, 0.5, 0.5, 1.];
                        process(
                            &mut fx,
                            rate,
                            &p,
                            &mut left[first..end],
                            &mut right[first..end],
                        );
                    }
                    [left, right]
                };
                for (a, b) in render(true).iter().zip(render(false)) {
                    for (x, y) in a[3584..].iter().zip(&b[3584..]) {
                        assert!((x - y).abs() < 1e-6, "{rate}, {mode}, {x}, {y}");
                    }
                }
            }
        }
    }
}

#[test]
fn filter_sweeps_remain_continuous_through_delayed_reversals() {
    for (name, control) in [
        ("AngleFilter", 3),
        ("BiquadHiLo", 1),
        ("BiquadOneHalf", 1),
        ("BiquadPlus", 3),
    ] {
        let p: Vec<_> = find(name).params.iter().map(|p| p.default).collect();
        repeated_sweep(name, &[control], &p, 0.015, 48000.);
    }
}

#[test]
fn boost_and_ceiling_edges_follow_the_delayed_clip_frame() {
    for (name, control, frame) in [
        ("ADClip7", 0, 2848),
        ("ADClip8", 0, 3232),
        ("ADClip9", 0, 2976),
        ("ADClip9", 3, 2080),
    ] {
        let triangle = |i: usize| {
            let j = i % 2048;
            j.min(2048 - j) as f32 / 1024.
        };
        let delay = find(name).latency_at(48000.) as usize;
        compare(
            name,
            control,
            32,
            frame,
            [triangle(frame - 32), triangle(frame)],
            delay,
            0.004,
        );
    }
}

#[test]
fn coarse_tone_edits_do_not_step_at_the_output() {
    // Ascending and descending 1/32 steps, including a change of
    // shaper and a stepped frequency. Measure at the reported delay.
    for (name, id, frame, a, b) in [
        ("CStrip2", 1, 1024, 31., 32.),
        ("CStrip2", 2, 3104, 32., 31.),
        ("CStrip", 1, 2976, 28., 29.),
        ("CStrip", 2, 3104, 32., 31.),
        ("EQ", 1, 2976, 28., 29.),
        ("EQ", 2, 3104, 32., 31.),
        ("Hull2", 2, 1152, 29., 28.),
        ("ConsoleLAChannel", 1, 3104, 32., 31.),
        ("Focus", 2, 1856, 7., 6.),
        ("Pear", 0, 2976, 28., 29.),
        ("Pear", 2, 1600, 15., 14.),
        ("Pear2", 2, 960, 29., 30.),
    ] {
        let delay = find(name).latency_at(48000.) as usize;
        compare(name, id, 32, frame, [a / 32., b / 32.], delay, 0.005);
    }
}

#[test]
fn menu_and_trim_changes_preserve_the_current_stereo_waveform() {
    for (name, id, frame, a, b) in [
        ("LRConvolve3", 1, 1536, 17., 16.),
        ("LRConvolve2", 0, 1024, 31., 32.),
        ("EveryConsole", 0, 2496, 13., 14.),
        ("EveryConsole", 1, 2016, 2., 1.),
        ("EveryConsole", 2, 3008, 29., 30.),
        ("Wider", 0, 2496, 13., 14.),
        ("Wider", 1, 96, 2., 3.),
        ("SweetWide", 1, 1152, 29., 28.),
    ] {
        let lag = find(name).latency_at(48000.) as usize;
        compare(name, id, 32, frame, [a / 32., b / 32.], lag, 0.005);
    }
}

#[test]
fn vacuum_drive_meets_the_previous_stage_at_every_join() {
    for count in 0..=4 {
        let edge = (count as f32).sqrt() * 0.5;
        for value in [edge.next_down(), edge.next_up().max(f32::MIN_POSITIVE)] {
            if (0.0..=1.0).contains(&value) {
                neighbor_response("HardVacuum", 0, edge, value, true);
            }
        }
    }
}
