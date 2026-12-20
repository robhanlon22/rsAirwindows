//! Check alignment of the clipped and dry signals against the latency reported to the host.
use super::{find, load_small};
use airwindows_host::Vst3;

#[test]
fn adclip8_keeps_every_frame_and_its_controls_through_mode_changes() {
    let d = find("ADClip8");
    assert_eq!(d.setup_parameter(), None);
    let mut processor = load_small(d);
    for process in [Vst3::process, Vst3::process_f32] {
        for rate in [44100., 44800., 48000., 51600., 96000., 192000.] {
            processor.reset();
            let delay = d.latency_at(rate) as usize;
            assert_eq!(
                delay,
                match rate as usize {
                    // Preserve the reported latency even where a
                    // denser rational approximation would change it.
                    44100 | 44800 => 6,
                    48000 | 51600 => 15,
                    96000 => 22,
                    192000 => 35,
                    _ => unreachable!(),
                }
            );
            let mut expected = vec![[0.; 2]; delay];
            let mut gains = airwindows_dsp::ramp::Gains::<2>::default();
            let mut fade = airwindows_dsp::ramp::Crossfade::<usize>::default();
            for i in 0..(rate * 0.006) as usize {
                let mode = [0, 7, 1, 6, 2, 5, 3, 4][i % 8];
                let boost = (i % 5) as f32 * 0.125;
                let ceiling = (i % 3) as f32 * 0.5;
                let controls = [boost, ceiling, d.menu_value(2, mode).unwrap() as f32];

                // Exercise a live edit on every frame below all knees.
                // Check the above-knee monitor separately after reset.
                let level = (1 + i % 127) as f64 / 65536.;
                let input = [level, -level * 0.875];
                let [boost, ceiling] = gains
                    .follow([boost, ceiling].map(f64::from), rate)
                    .map(|v| v as f32);
                let db = f64::from(boost) * 18.0;
                let gain = 10.0_f64.powf(db / 20.0);
                let (a, b, mix) = fade.advance(mode, rate);
                let output = input.map(|sample| {
                    let route = |m: usize| {
                        let depth = m.saturating_sub(1).max(1) as i32;
                        match m {
                            1 => sample,
                            2 => ((sample * gain).abs() - 1.).max(0.),
                            _ => sample * (1. + (gain - 1.) / f64::from(depth)).powi(depth),
                        }
                    };
                    let value = route(a) * (1. - mix) + route(b) * mix;
                    value * 1.618033988749894 * (1. + f64::from(ceiling) * 0.23594733) * 0.5
                });
                let [l, r] = std::mem::replace(&mut expected[i % delay], output);
                let [mut left, mut right] = input.map(|sample| [sample]);
                process(&mut processor, rate, &controls, &mut left, &mut right);
                assert!(
                    (left[0] - l).abs() < 2e-6 && (right[0] - r).abs() < 2e-6,
                    "frame {i} at {rate} Hz: {left:?}, {right:?}, expected {l}, {r}"
                );
            }
            assert_eq!(processor.latency() as usize, delay);
            processor.reset();
            let clips = [0., 0., d.menu_value(2, 2).unwrap() as f32];
            let mut left = vec![0.; delay + 2];
            let mut right = left.clone();
            left[0] = 1.25;
            right[0] = -1.125;
            process(&mut processor, rate, &clips, &mut left, &mut right);
            for (i, (&l, &r)) in left.iter().zip(&right).enumerate() {
                let peak = if i == delay {
                    1.618033988749894 * 0.125
                } else {
                    0.
                };
                assert!(
                    (l - peak).abs() < 1e-6 && (r - 0.5 * peak).abs() < 1e-6,
                    "clips frame {i} at {rate} Hz gave {l}, {r}"
                );
            }
        }
    }
}

#[test]
fn adclip8_keeps_the_same_edges_when_a_host_splits_a_block() {
    let d = find("ADClip8");
    for process in [Vst3::process, Vst3::process_f32] {
        let mut whole = load_small(d);
        let mut split = load_small(d);
        for mode in [7, 0, 4, 2, 6, 1, 3, 5, 7] {
            let controls = [0.8, 0.7, d.menu_value(2, mode).unwrap() as f32];
            let mut left: [f64; 67] = std::array::from_fn(|i| (i as f64 * 0.37).cos());
            let mut right = left.map(|x| -0.625 * x);
            let (mut l, mut r) = (left, right);
            process(&mut whole, 48_000., &controls, &mut left, &mut right);
            for (a, b) in l.chunks_mut(3).zip(r.chunks_mut(3)) {
                process(&mut split, 48_000., &controls, a, b);
            }
            assert_eq!((left, right), (l, r), "mode {mode}");
        }
    }
}

#[test]
fn adclip8_discards_samples_from_inactive_stages() {
    let mut processor = load_small(find("ADClip8"));
    for process in [Vst3::process, Vst3::process_f32] {
        for mode in [0., 0.3] {
            processor.reset();
            let deep = [0., 0.883, 1.];
            process(
                &mut processor,
                48000.,
                &deep,
                &mut [0.2; 32],
                &mut [-0.2; 32],
            );
            process(
                &mut processor,
                48000.,
                &[0., 0.883, mode],
                &mut [0.; 1024],
                &mut [0.; 1024],
            );
            let mut left = [0.; 16];
            let mut right = left;
            process(&mut processor, 48000., &deep, &mut left, &mut right);
            for sample in left.into_iter().chain(right) {
                assert!(sample.abs() < 1e-6, "mode {mode} returned {sample}");
            }
        }
    }
}

#[test]
fn pop2_aligns_dry_and_wet_even_when_leaving_full_wet() {
    let mut processor = load_small(find("Pop2"));
    for process in [Vst3::process, Vst3::process_f32] {
        for rate in [44100., 96000., 192000.] {
            processor.reset();
            let latency = (rate / 44_100_f64).ceil() as usize;
            let mut history = [0.; 5];
            for wet in [1., 0., 0.5, 0.25, 0.75, 1.] {
                // Unity below threshold. A one-frame mismatch would cancel
                // this alternating signal at half mix.
                let mut left: [f64; 17] =
                    std::array::from_fn(|i| if i % 2 == 0 { 0.125 } else { -0.125 });
                let mut right = left.map(|x| -0.5 * x);
                let dry = left;
                process(
                    &mut processor,
                    rate,
                    &[0., 0., 0., 1., wet],
                    &mut left,
                    &mut right,
                );
                for ((l, r), input) in left.into_iter().zip(right).zip(dry) {
                    let previous = history[latency - 1];
                    assert!(
                        (l - previous).abs() < 1e-6 && (r + previous * 0.5).abs() < 1e-6,
                        "mix {wet} at {rate} Hz: {l}, {r}, expected left {previous}"
                    );
                    history.copy_within(..4, 1);
                    history[0] = input;
                }
            }
            assert_eq!(processor.latency(), latency as u32);
        }
    }
}

// The previous sample was driven with the old gain, even when the
// first frame of the next buffer selects a different output mode.
#[test]
fn adclip9_uses_the_delayed_frames_gain_for_match_and_clip_only() {
    let mut p = load_small(find("ADClip9"));
    for render in [Vst3::process, Vst3::process_f32] {
        for rate in [44_100., 48_000., 88_200., 96_000., 192_000.] {
            let delay = find("ADClip9").latency_at(rate) as usize;
            p.reset();
            let mut l = [0.01];
            let mut r = [-0.02];
            render(&mut p, rate, &[0., 1., 0.7, 0.75, 0.5], &mut l, &mut r);
            assert_eq!((l, r), ([0.], [0.]));
            for _ in 0..delay - 1 {
                render(&mut p, rate, &[0., 0., 0.7, 0.75, 0.5], &mut l, &mut r);
                assert_eq!((l, r), ([0.], [0.]));
            }
            render(&mut p, rate, &[0., 0., 0.7, 0.75, 0.5], &mut l, &mut r);
            assert!((l[0] - 0.01).abs() < 1e-8 && (r[0] + 0.02).abs() < 1e-8);
            // On an edit after the impulse, the delayed frame should
            // carry the correct gain in each endpoint of the fade.
            let mut attack = |first, rest| {
                p.reset();
                let mut l = [0.7];
                let mut r = [-0.7];
                render(&mut p, rate, &[1., 0., 0.7, 0.75, first], &mut l, &mut r);
                for _ in 0..delay {
                    assert_eq!((l, r), ([0.], [0.]));
                    render(&mut p, rate, &[0., 0., 0.7, 0.75, rest], &mut l, &mut r);
                }
                [l[0], r[0]]
            };
            let [l, r] = attack(1., 1.);
            assert!((-0.71..-0.55).contains(&l), "left {l}");
            assert!((0.55..0.71).contains(&r), "right {r}");
            let from = attack(0., 0.);
            let moved = attack(0., 1.);
            let mix = delay as f64 * 500. / rate;
            for i in 0..2 {
                let expected = from[i] * (1. - mix) + [l, r][i] * mix;
                assert!(
                    (moved[i] - expected).abs() < 1e-6,
                    "{rate} Hz gave {moved:?}"
                );
            }
        }
    }
}

#[test]
fn adclip9_at_minimum_noise_cannot_promote_quiet_samples_to_the_ceiling() {
    let mut p = load_small(find("ADClip9"));
    for render in [Vst3::process, Vst3::process_f32] {
        for level in [0., 1e-15, 0.001] {
            p.reset();
            let mut l = [level; 64];
            let mut r = [-level; 64];
            render(&mut p, 44_100., &[0., 0., 0., 1., 0.], &mut l, &mut r);
            for sample in l.into_iter().chain(r) {
                assert!(
                    sample.abs() <= 1.035 * level,
                    "input {level}, output {sample}"
                );
            }
        }
    }
}

#[test]
fn adclip_monitor_reaches_its_endpoint_in_two_milliseconds() {
    for (name, normal, lagged) in [
        ("ADClip7", &[0., 0.5, 0., 0.][..], false),
        ("ADClip8", &[0., 0.75, 0.][..], true),
        ("ADClip9", &[0., 0., 0.7, 0.75, 0.][..], false),
    ] {
        let d = find(name);
        let mut processor = load_small(d);
        let mut monitor = normal.to_vec();
        let index = monitor.len() - 1;
        monitor[index] = d.menu_value(index, 2).unwrap() as f32;
        for render in [Vst3::process, Vst3::process_f32] {
            for rate in [44_100., 47_999.5, 48_000., 88_201., 96_000., 192_000.] {
                processor.reset();
                let delay = if lagged {
                    d.latency_at(rate) as usize
                } else {
                    0
                };
                let size = (rate * 0.002) as usize + delay + 16;
                let mut l = vec![0.125; size];
                let mut r = vec![-0.08; size];
                render(&mut processor, rate, normal, &mut l, &mut r);
                let dry = [l[size - 1], r[size - 1]];
                assert!(dry[0] > 0.08 && dry[1] < -0.05);
                for (controls, opening) in [(&monitor[..], false), (normal, true)] {
                    l.fill(0.125);
                    r.fill(-0.08);
                    render(&mut processor, rate, controls, &mut l, &mut r);
                    for (i, (&a, &b)) in l.iter().zip(&r).enumerate() {
                        let elapsed = (i + 1).saturating_sub(delay) as f64;
                        let fraction = (elapsed * 500. / rate).min(1.);
                        let amount = if opening { fraction } else { 1. - fraction };
                        assert!(
                            (a - dry[0] * amount).abs() < 1e-6
                                && (b - dry[1] * amount).abs() < 1e-6,
                            "{name} at {rate} Hz frame {i} gave {a}, {b} vs {dry:?} * {amount}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn adclip_drive_preserves_the_upper_octave() {
    use std::f64::consts::TAU;
    // A modest input with enough boost to exercise attack, recovery
    // and previous-frame drive. Coherent 100 ms windows at 19.65 kHz
    // avoid small-integer ratios such as 18/48 or 18/96.
    for (name, controls, expected) in [
        ("ADClip7", &[0.68, 0.68, 0.68, 0.][..], 1.784),
        ("ADClip8", &[0.68, 0.68, 0.][..], -6.821),
        ("ADClip9", &[0.68, 0.68, 0.68, 0.68, 0.][..], -2.599),
    ] {
        let d = find(name);
        let mut processor = load_small(d);
        for render in [Vst3::process, Vst3::process_f32] {
            for rate in [44100usize, 48000, 88200, 96000, 176400, 192000] {
                processor.reset();
                let n = rate / 10;
                let lag = d.latency_at(rate as f64) as usize;
                let phase = |i: usize| (TAU * (19650 * (i % n)) as f64 / rate as f64).sin_cos();
                let (mut l, mut r): (Vec<_>, Vec<_>) = (0..3 * n + lag)
                    .map(|i| {
                        let (s, c) = phase(i);
                        (0.5 * s, 0.41 * c)
                    })
                    .unzip();
                for (a, b) in l.chunks_mut(317).zip(r.chunks_mut(317)) {
                    render(&mut processor, rate as f64, controls, a, b);
                }
                let (mut a, mut b) = (0., 0.);
                for (i, &x) in l[2 * n + lag..].iter().enumerate() {
                    let (s, c) = phase(i);
                    a += x * s;
                    b += x * c;
                }
                let db = 20. * (4. * a.hypot(b) / n as f64).log10();
                assert!(
                    (db - expected).abs() < 0.06,
                    "{name} at {rate} Hz gave {db} dB"
                );
            }
        }
    }
}
