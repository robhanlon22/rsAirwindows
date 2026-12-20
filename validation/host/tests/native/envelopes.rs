//! Check envelope memory independently of the comparison fixtures.
use super::{find, load, load_small};
use airwindows_host::Vst3;

fn render(
    effect: &mut Vst3<'_>,
    single: bool,
    params: &[f32],
    left: &mut [f64],
    right: &mut [f64],
) {
    if single {
        effect.process_f32(44100., params, left, right);
    } else {
        effect.process(44100., params, left, right);
    }
}

#[test]
fn shortest_power_sag_window_retires_each_sample_exactly_once() {
    // At half Depth the detector sees 0.25 * 2.5. It loses 1e-6 each frame.
    for single in [false, true] {
        let mut effect = load(find("PowerSag"));
        let mut left = vec![0.25; 8192];
        let mut right = vec![-0.25; 8192];
        render(&mut effect, single, &[0.5, 0.], &mut left, &mut right);
        for (i, (l, r)) in left.into_iter().zip(right).enumerate() {
            let thickness = 0.25 - 2e-6 * (i + 1) as f64;
            let expected = 0.25 * (1. - thickness) + (1. - 0.25f64.cos()) * thickness;
            assert!(
                (l - expected).abs() < 1e-6 && (r + expected).abs() < 1e-6,
                "{i}: {l} {r} expected ±{expected}"
            );
        }
    }
}

#[test]
fn maximum_range_keeps_all_16384_samples_in_the_sag_detector() {
    for single in [false, true] {
        let mut effect = load(find("PowerSag2"));
        let mut left = vec![0.5; 32769];
        let mut right = vec![-0.25; 32769];
        render(&mut effect, single, &[1., 1.], &mut left, &mut right);
        for i in [511, 4095, 16383, 16384, 32768] {
            let level = 128.0 / (i + 1).min(16384) as f64;
            assert!(
                (left[i] - level).abs() < 1e-6 && (right[i] + level).abs() < 1e-6,
                "frame {i}: {} {}",
                left[i],
                right[i]
            );
        }
    }
}

#[test]
fn range_changes_read_the_actual_recent_levels_even_after_overload() {
    for single in [false, true] {
        let mut effect = load(find("PowerSag2"));
        let mut left = vec![0.5; 16_384];
        let mut right = vec![-0.25; 16_384];
        render(&mut effect, single, &[0., 1.], &mut left, &mut right);
        // Both reads use the exact new history immediately. Their sag
        // transfers fade for two milliseconds rather than jumping by
        // nearly half scale between the shortest and longest windows.
        let mut previous = 1.;
        for range in [0.8f32, 1.0, 0.125, 0., 0.5, 0.99999, 1.] {
            let length = (f64::from(range).powf(4.) * 16383.).floor() + 1.;
            let gain = 1. / length.sqrt();
            let mut l = [0.5; 90];
            let mut r = [-0.25; 90];
            render(&mut effect, single, &[range, 1.], &mut l, &mut r);
            for (i, (left, right)) in l.into_iter().zip(r).enumerate() {
                let u = ((i + 1) as f64 / 88.2).min(1.);
                let mix = u * u * (3. - 2. * u);
                let expected = |x: f64| x.min(previous) * (1. - mix) + x.min(gain) * mix;
                assert!(
                    (left - expected(0.5)).abs() < 1e-6 && (right + expected(0.25)).abs() < 1e-6,
                    "{range} frame {i}: {left} {right}"
                );
            }
            previous = gain;
        }
        left.fill(f64::from(f32::MAX));
        right.fill(-16.0);
        render(&mut effect, single, &[1., 1.], &mut left, &mut right);
        left.fill(0.5);
        right.fill(-0.25);
        render(&mut effect, single, &[1., 1.], &mut left, &mut right);
        assert!((left[16383] - 1. / 128.).abs() < 1e-6);
        assert!((right[16383] + 1. / 128.).abs() < 1e-6);
    }
}

#[test]
fn brass_rider_releases_after_dry_playback_without_reversing_polarity() {
    for single in [false, true] {
        for wet in [0., 0.01, 1.] {
            let mut effect = load(find("BrassRider"));
            let mut seed = 31u32;
            let mut left = [0.; 257];
            let mut right = left;
            for block in 0..512 {
                for x in left.iter_mut().chain(&mut right) {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    *x = if block < 300 {
                        (f64::from(seed) / f64::from(u32::MAX) - 0.5) * 0.25
                    } else {
                        1e-10
                    };
                }
                render(&mut effect, single, &[0.5, wet], &mut left, &mut right);
            }
            // Both averaging windows are empty now. Thresh at zero
            // prevents the quiet probe from triggering the detector.
            left.fill(0.001);
            right.fill(-0.001);
            render(&mut effect, single, &[0., 1.], &mut left, &mut right);
            for x in left.iter().chain(&right) {
                assert!(x.abs() < 1e-7, "wet {wet}, single={single} produced {x}");
            }
        }
    }
}

#[test]
fn lr_convolve3_follows_the_decaying_trigger_in_either_direction() {
    for render in [Vst3::process, Vst3::process_f32] {
        // Keep the original three-frame recurrence exact at unity.
        let rate = 44100.;
        for channel in [0., 0.5, 1.] {
            let mut p = load_small(find("LRConvolve3"));
            let mut carrier = [0.5, -0.5, 0.5];
            let mut trigger = [1., -0.125, 0.125];
            let (left, right) = if channel > 0.5 {
                (&mut trigger, &mut carrier)
            } else {
                (&mut carrier, &mut trigger)
            };
            let controls = [1., channel];
            // Cross the host buffer boundary just after the peak.
            render(&mut p, rate, &controls, &mut left[..1], &mut right[..1]);
            render(&mut p, rate, &controls, &mut left[1..], &mut right[1..]);
            let release = 0.5;
            let next: f64 = 0.125 + (1. - 0.125) * release;
            let last = 0.125 + (next - 0.125) * release;
            for channel in [carrier, trigger] {
                for (actual, power) in channel.into_iter().zip([1., -next, last]) {
                    let expected = (0.5 * power.abs()).sqrt().copysign(power);
                    assert!(
                        (actual - expected).abs() < 1e-6,
                        "{rate} {actual} vs {expected}"
                    );
                }
            }
        }
    }
}

#[test]
fn trigger_decay_tracks_the_same_physical_instants_with_either_carrier() {
    let d = find("LRConvolve3");
    // At every 1/300 s both clocks land on a sample, including at 48
    // and 192 kHz. Use a band-limited trigger so that reconstruction
    // does not change the level supplied to the envelope detector.
    let trigger = |i: usize, rate: usize| {
        0.55 + 0.375 * (std::f64::consts::TAU * 1670. * i as f64 / rate as f64).sin()
    };
    let mut envelope: f64 = 0.;
    let expected: Vec<_> = (0..4410)
        .map(|i| {
            let level = trigger(i, 44100);
            envelope = 0.5 * (envelope.max(level) + level);
            (0.5 * envelope).sqrt()
        })
        .collect();
    for rate in [44100, 48000, 88200, 96000, 176400, 192000] {
        for render in [Vst3::process, Vst3::process_f32] {
            for side in [0., 0.5, 1.] {
                let mut fx = load_small(d);
                let lag = d.latency_at(rate as f64) as usize;
                let len = rate / 10 + lag;
                let mut a = vec![0.5; len];
                let mut b: Vec<_> = (0..len).map(|i| trigger(i, rate)).collect();
                if side > 0.5 {
                    std::mem::swap(&mut a, &mut b);
                }
                for (l, r) in a.chunks_mut(137).zip(b.chunks_mut(137)) {
                    render(&mut fx, rate as f64, &[1., side], l, r);
                }
                for k in 4..29 {
                    for observed in [&a, &b] {
                        let x = observed[lag + k * rate / 300];
                        let y = expected[k * 147];
                        assert!((x - y).abs() < 0.00008, "{rate} Hz at {k}: {x} vs {y}");
                    }
                }
            }
        }
    }
}

#[test]
fn either_input_can_close_lr_convolve3_without_amplifying_noise() {
    for render in [Vst3::process, Vst3::process_f32] {
        for channel in [0., 1.] {
            for smooth in [0., 1.] {
                for (l, r) in [(0., 0.5), (0.5, 0.)] {
                    let mut p = load_small(find("LRConvolve3"));
                    let controls = [smooth, channel];
                    render(&mut p, 44_100., &controls, &mut [1.], &mut [1.]);
                    let mut left = [l; 256];
                    let mut right = [r; 256];
                    render(&mut p, 44_100., &controls, &mut left, &mut right);
                    let start = if smooth == 0. { 0 } else { 128 };
                    for sample in left[start..].iter().chain(&right[start..]) {
                        assert!(
                            sample.abs() < 1e-10,
                            "channel {channel}, smooth {smooth}, input {l}/{r} produced {sample}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn compresaturator_at_full_expand_keeps_the_current_peak() {
    for render in [Vst3::process, Vst3::process_f32] {
        let mut p = load_small(find("Compresaturator"));
        // Give the randomized window time to grow to all 5,000 samples.
        for _ in 0..40 {
            render(
                &mut p,
                44_100.,
                &[0.5, 0., 1., 1., 1.],
                &mut [0.; 1000],
                &mut [0.; 1000],
            );
        }
        let controls = [0.5, 1., 1., 1., 1.];
        let mut left = [0.75; 2];
        let mut right = [-0.75; 2];
        render(&mut p, 44_100., &controls, &mut left[..1], &mut right[..1]);
        render(&mut p, 44_100., &controls, &mut left[1..], &mut right[1..]);

        let first = 0.75_f64.sin();
        let strength = 2. + 5000. / 3000. * 2.;
        let spill = ((0.75 - first) * strength) as f32;
        let gain = 1. / (1. + f64::from(spill) / 5000. * strength);
        let second = (0.75 * gain).sin();
        for (frame, expected) in [first, second].into_iter().enumerate() {
            assert!(
                (left[frame] - expected).abs() < 1e-6,
                "left frame {frame}: {}",
                left[frame]
            );
            assert!(
                (right[frame] + expected).abs() < 1e-6,
                "right frame {frame}: {}",
                right[frame]
            );
        }
    }
}

#[test]
fn a_desk_retires_the_first_sample_like_any_other() {
    for (name, params, window, capacity) in [
        ("TransDesk", &[][..], 3, 9),
        ("TubeDesk", &[], 549, 2450),
        ("Desk4", &[0., 0., 0.5, 0., 1., 1.], 1, 4900),
    ] {
        let mut p = load_small(find(name));
        for process in [Vst3::process, Vst3::process_f32] {
            // Two pulses, one detector window apart. Shift the right side
            // by a frame so that only the left pulse falls on the old wrap point.
            for start in [0, capacity + 1, 2 * (capacity + 1)] {
                p.reset();
                let end = start + window;
                let mut l = vec![2f64.powi(-30); end + 2];
                let mut r = l.clone();
                l[start] = 1.;
                l[end] = 1.;
                r[start + 1] = 1.;
                r[end + 1] = 1.;
                for (x, y) in l.chunks_mut(512).zip(r.chunks_mut(512)) {
                    process(&mut p, 44_100., params, x, y);
                }
                assert!(l[end] > 0.5);
                assert!(
                    (l[end] - r[end + 1]).abs() < 1e-6,
                    "{name} at {start}: {} vs {}",
                    l[end],
                    r[end + 1]
                );
            }
        }
    }
}

#[test]
fn off_axis_cabs_stays_quiet_and_tracks_both_polarities() {
    let mut p = load_small(find("Cabs"));
    for rate in [44_100., 96_000., 192_000.] {
        for process in [Vst3::process, Vst3::process_f32] {
            p.reset();
            let mut l = [0.; 1024];
            let mut r = l;
            process(&mut p, rate, &[0., 1., 1., 0., 1., 1.], &mut l, &mut r);
            for sample in l.into_iter().chain(r) {
                assert!(
                    sample.abs() < 1e-7,
                    "Cabs at {rate} Hz returned {sample} on silence"
                );
            }
            // Below the slew limits the opposite input should produce
            // the opposite output. Use both sides of the old DC step.
            for x in [1e-8, 0.005, 0.025] {
                p.reset();
                l.fill(x);
                r.fill(-x);
                process(&mut p, rate, &[0., 0., 0., 0., 1., 1.], &mut l, &mut r);
                for (a, b) in l.into_iter().zip(r) {
                    assert!((a + b).abs() < 2e-7, "Cabs at {rate}, {x} gave {a} and {b}");
                }
                assert!(l.iter().any(|s| s.abs() > x * 0.1), "Cabs lost {x}");
            }
        }
    }
}

#[test]
fn changing_cabinet_during_silence_does_not_hold_an_old_level() {
    // Keep the input above the noise guard. Only the cabinet used
    // during the gap differs between the two renders.
    const LOW: f64 = 1. / 1073741824.;
    for (name, controls, index, other, frames, probe) in [
        ("Cabs", &[0., 1., 0.33, 0., 0., 1.][..], 3, 1., 4, 0.1),
        ("BussColors4", &[0.2, 0.75, 0.5, 1.], 0, 0.43, 3, 0.75),
    ] {
        let mut p = load_small(find(name));
        for process in [Vst3::process, Vst3::process_f32] {
            let mut run = |setting| {
                p.reset();
                process(
                    &mut p,
                    44_100.,
                    controls,
                    &mut [0.75; 4][..frames],
                    &mut [0.75; 4][..frames],
                );
                let mut gap = controls.to_vec();
                gap[index] = setting;
                process(&mut p, 44_100., &gap, &mut [LOW; 512], &mut [LOW; 512]);
                let mut l = [LOW; 64];
                l[0] = probe;
                let mut r = l;
                process(&mut p, 44_100., controls, &mut l, &mut r);
                [l, r]
            };
            let steady = run(controls[index]);
            let switched = run(other);
            for (a, b) in steady
                .into_iter()
                .flatten()
                .zip(switched.into_iter().flatten())
            {
                assert!((a - b).abs() < 1e-6, "{name} expected {a}, got {b}");
            }
        }
    }
}

#[test]
fn cabs_size_automation_between_updates_does_not_touch_the_envelope() {
    let mut p = load_small(find("Cabs"));
    for process in [Vst3::process, Vst3::process_f32] {
        let mut render = |change: bool| {
            p.reset();
            let mut input = [0., 1., 0.33, 0., 0., 1.];
            let mut out = Vec::new();
            for i in 0_usize..512 {
                // Cabinet controls belong to the frame at or immediately
                // before the center of the input window. A 192 kHz host
                // alternates between four and five frames per update.
                let half = 105; // ceil(24 * 192000 / 44100)
                let age = i + half;
                let center = (age * 44100).div_ceil(192000) * 192000 / 44100;
                let captured = i == 0 || center == age;
                input[3] = if change && !captured { 1. } else { 0. };
                let mut l = [if i % 7 == 0 { 0.125 } else { -0.375 }];
                let mut r = [0.125];
                process(&mut p, 192_000., &input, &mut l, &mut r);
                out.push([l[0], r[0]]);
            }
            out
        };
        assert_eq!(render(true), render(false));
    }
}

#[test]
fn supply_window_changes_during_quiet_input_preserve_the_probe_level() {
    const LOW: f64 = 1. / 1073741824.;
    for (name, start, index, warm, frames) in [
        ("PowerSag", &[0.5, 0.][..], 1, 0.25, 4096),
        ("Desk4", &[0., 0., 0.625, 0., 1., 1.], 3, 0.75, 2048),
    ] {
        let mut p = load_small(find(name));
        for process in [Vst3::process, Vst3::process_f32] {
            let mut run = |setting| {
                p.reset();
                process(&mut p, 44_100., start, &mut [warm], &mut [-warm]);
                let mut gap = start.to_vec();
                gap[index] = setting;
                for _ in 0..frames / 1024 {
                    process(&mut p, 44_100., &gap, &mut [LOW; 1024], &mut [-LOW; 1024]);
                }
                let mut l = [0.125];
                let mut r = [-0.125];
                process(&mut p, 44_100., start, &mut l, &mut r);
                [l[0], r[0]]
            };
            for (a, b) in run(0.).into_iter().zip(run(1.)) {
                assert!(
                    a.abs() > 0.1 && (a - b).abs() < 1e-6,
                    "{name} expected {a}, got {b}"
                );
            }
        }
    }
}

#[test]
fn widening_power_sag_excludes_an_overload_at_the_retiring_tap() {
    let mut p = load_small(find("PowerSag"));
    for process in [Vst3::process, Vst3::process_f32] {
        let mut run = |first| {
            p.reset();
            let low = 1. / 1073741824.;
            process(
                &mut p,
                44_100.,
                &[0.5, 0.],
                &mut [first, low, low],
                &mut [-first, -low, -low],
            );
            // At Speed 0.025 the window contains this frame and the two quiet ones.
            let mut l = [0.25];
            let mut r = [-0.25];
            process(&mut p, 44_100., &[0.5, 0.025], &mut l, &mut r);
            [l[0], r[0]]
        };
        for (a, b) in run(0.5).into_iter().zip(run(f64::from(f32::MAX))) {
            assert!(a.abs() > 0.2 && (a - b).abs() < 1e-6, "{a} vs {b}");
        }
    }
}

#[test]
fn inactive_logical4_stages_release_their_supply_history() {
    const LOW: f64 = 1. / 1073741824.;
    let mut p = load_small(find("Logical4"));
    let mut gap = [LOW; 1024];
    for process in [Vst3::process, Vst3::process_f32] {
        for ratio in [0., 0.6] {
            let mut run = |mut remaining: usize| {
                p.reset();
                let active = &[0., 1., 0., 0.5, 1.];
                process(&mut p, 44100., active, &mut [0.75], &mut [0.75]);
                while remaining > 0 {
                    let n = remaining.min(gap.len());
                    gap[..n].fill(LOW);
                    process(
                        &mut p,
                        44100.,
                        &[0., ratio, 0., 0.5, 1.],
                        &mut gap[..n],
                        &mut [LOW; 1024][..n],
                    );
                    remaining -= n;
                }
                let mut l = [0.75];
                let mut r = l;
                process(&mut p, 44100., active, &mut l, &mut r);
                [l[0], r[0]]
            };
            // Same gain lane. Only the first probe could retire the
            // original sample a second time after 64 turns of the old ring.
            for (a, b) in run(499 * 64 + 1).into_iter().zip(run(499 * 64 + 3)) {
                assert!(
                    a.abs() > 0.01 && (a - b).abs() < 1e-6,
                    "ratio {ratio}: {a} vs {b}"
                );
            }
        }
    }
}
