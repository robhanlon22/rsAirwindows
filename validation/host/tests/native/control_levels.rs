//! Changes to an effect's internal units must not amplify stored audio.
use super::{Vst3, find, load_small};

#[test]
fn increasing_distance_does_not_raise_the_tail_above_the_previous_level() {
    let mut p = load_small(find("Distance"));
    for rate in [44100., 96000., 192000.] {
        for render in [Vst3::process, Vst3::process_f32] {
            p.reset();
            let mut l = [0.125; 1024];
            let mut r = [-0.0625; 1024];
            render(&mut p, rate, &[0., 1.], &mut l, &mut r);
            let end = [l[1023], r[1023]];
            // The distance ramp begins at the outgoing setting. Compare
            // the first release sample against the same input stop with
            // the edit withheld, allowing for converter latency.
            l.fill(0.);
            r.fill(0.);
            render(&mut p, rate, &[0., 1.], &mut l, &mut r);
            let latency = find("Distance").latency_at(rate) as usize;
            let previous = [l[latency], r[latency]];
            p.reset();
            render(
                &mut p,
                rate,
                &[0., 1.],
                &mut [0.125; 1024],
                &mut [-0.0625; 1024],
            );
            l.fill(0.);
            r.fill(0.);
            render(&mut p, rate, &[1., 1.], &mut l, &mut r);
            for ((tail, last), reference) in [&l, &r].into_iter().zip(end).zip(previous) {
                assert!(last.abs() > 0.05);
                assert!(
                    (tail[latency] - reference).abs() < 0.001,
                    "{rate} Hz, {reference} to {}",
                    tail[latency]
                );
                assert!(tail[latency..].iter().all(|x| x.abs() < last.abs() + 0.001));
            }
        }
    }
}

#[test]
fn changing_coils2_drive_or_bandwidth_does_not_undo_saturation() {
    let mut p = load_small(find("Coils2"));
    for (amplitude, before, after) in [
        (0.0001, [0.99, 0.5, 1.], [0., 0.5, 1.]),
        (0.125, [0., 0.25, 1.], [0., 1., 1.]),
        (0.125, [0.99, 0., 1.], [0., 1., 1.]),
    ] {
        for rate in [44100., 96000., 192000.] {
            for render in [Vst3::process, Vst3::process_f32] {
                p.reset();
                let mut l = [amplitude; 1024];
                let mut r = [-amplitude; 1024];
                render(&mut p, rate, &before, &mut l, &mut r);
                for _ in 0..8 {
                    l.fill(0.);
                    r.fill(0.);
                    render(&mut p, rate, &after, &mut l, &mut r);
                    assert!(
                        l.iter().chain(&r).all(|x| x.abs() < 2.5 * amplitude),
                        "{rate} Hz, {before:?} to {after:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn shrinking_the_dark_noise_reservoir_does_not_burst_or_shift_dc() {
    let mut p = load_small(find("DarkNoise"));
    for dark in [0., 1.] {
        for render in [Vst3::process, Vst3::process_f32] {
            p.reset();
            let mut sum = [0.; 2];
            let mut energy = [0.; 2];
            for block in 0..92 {
                let frequency = if block < 12 { 1. } else { 0. };
                let mut left = [0.; 1024];
                let mut right = left;
                render(
                    &mut p,
                    44100.,
                    &[frequency, dark, 1., 1.],
                    &mut left,
                    &mut right,
                );
                for (ch, lane) in [&left, &right].into_iter().enumerate() {
                    assert!(
                        lane.iter().all(|s| s.abs() < 0.7),
                        "Dark {dark}, block {block}"
                    );
                    // Measure 65,536 samples once only two bins remain.
                    if block >= 28 {
                        for &x in lane {
                            sum[ch] += x;
                            energy[ch] += x * x;
                        }
                    }
                }
            }
            for ch in 0..2 {
                assert!((sum[ch] / 65536.).abs() < 0.005, "offset on channel {ch}");
                assert!(
                    energy[ch] / 65536. > 0.005,
                    "lost the noise on channel {ch}"
                );
            }
        }
    }
}

#[test]
fn butter_compressors_keep_both_gain_banks_bounded_after_one_sided_audio() {
    for (name, settings) in [
        ("ButterComp", &[1., 1.][..]),
        ("ButterComp2", &[1., 0.5, 1.]),
    ] {
        let mut p = load_small(find(name));
        for render in [Vst3::process, Vst3::process_f32] {
            p.reset();
            for _ in 0..128 {
                render(
                    &mut p,
                    44100.,
                    settings,
                    &mut [-0.25; 1024],
                    &mut [0.25; 1024],
                );
            }
            let mut l = [0.25; 1024];
            let mut r = [-0.25; 1024];
            render(&mut p, 44100., settings, &mut l, &mut r);
            for (x, y) in l.into_iter().zip(r) {
                assert!(
                    (0.01..1.).contains(&x) && (x + y).abs() < 1e-5,
                    "{name} on reversal {x}, {y}"
                );
            }
        }
    }
}

#[test]
fn dynamics3_mono_detects_both_polarities_at_the_same_level() {
    let mut p = load_small(find("Dynamics3Mono"));
    for render in [Vst3::process, Vst3::process_f32] {
        p.reset();
        for _ in 0..16 {
            let mut l = [-1.; 1024];
            let mut r = [1.; 1024];
            render(&mut p, 44100., &[0., 0., 0., 0.75], &mut l, &mut r);
            for (x, y) in l.into_iter().zip(r) {
                assert!(
                    x.abs() < 2. && (x + y).abs() < 1e-5,
                    "asymmetric output {x}, {y}"
                );
            }
        }
    }
}

#[test]
fn strip_compression_tracks_a_polarity_change_across_both_banks() {
    for (name, compress) in [("CStrip", 8), ("CStrip2", 7)] {
        let d = find(name);
        let mut params: Vec<_> = d.params.iter().map(|parameter| parameter.default).collect();
        params[compress] = 1.;
        params[compress + 1] = 1.;
        let mut p = load_small(d);
        for render in [Vst3::process, Vst3::process_f32] {
            p.reset();
            for _ in 0..4 {
                render(
                    &mut p,
                    44100.,
                    &params,
                    &mut [-0.25; 1024],
                    &mut [0.25; 1024],
                );
            }
            // The first positive sample still carries the previous negative
            // level into the detector. Its gain bank is audible two frames later.
            let mut l = [0.25; 128];
            l[0] = 0.0625;
            let mut r = l.map(|x| -x);
            render(&mut p, 44100., &params, &mut l, &mut r);
            assert!(l[2] > 0.1 && r[2] < -0.1);
            for (x, y) in l.into_iter().zip(r) {
                assert!(x.abs() < 1. && (x + y).abs() < 1e-5, "{name} {x}, {y}");
            }
        }
    }
}

#[test]
fn gates_pass_the_first_attack_of_either_polarity() {
    for name in ["DigitalBlack", "PointyGuitar", "PunchyGuitar"] {
        let (params, amplitude): (&[f32], f64) = if name == "DigitalBlack" {
            (&[0., 1.], 0.01)
        } else {
            (&[0., 0.5, 0.5, 0.5, 0.5, 0.5, 1., 0., 0., 1.], 0.25)
        };
        for process in [Vst3::process, Vst3::process_f32] {
            for sign in [1., -1.] {
                let mut fx = load_small(find(name));
                let mut left = [amplitude * sign; 12];
                // Both channels should also stay open across the first crossing.
                left[11] = -left[0];
                let mut right = left.map(|v| -v);
                process(&mut fx, 44100., params, &mut left, &mut right);
                for (i, (l, r)) in left.into_iter().zip(right).enumerate() {
                    let polarity = if i == 11 { -sign } else { sign };
                    assert!(
                        l * polarity > 0.009 && (l + r).abs() < 1e-6,
                        "{name} {l} {r}"
                    );
                }
            }
        }
    }
}

#[test]
fn open_guitar_gates_do_not_amplify_the_silence_guard() {
    let controls = &[1., 1., 1., 1., 1., 1., 1., 0., 0., 1.];
    for name in ["PointyGuitar", "PunchyGuitar"] {
        for process in [Vst3::process, Vst3::process_f32] {
            let mut fx = load_small(find(name));
            process(
                &mut fx,
                44100.,
                controls,
                &mut [-0.25; 100],
                &mut [-0.25; 100],
            );
            let mut left = [0.; 1024];
            let mut right = left;
            process(&mut fx, 44100., controls, &mut left, &mut right);
            // Allow the short EQ tail to settle while the gate stays open.
            assert!(left.iter().chain(&right).all(|x| x.is_finite()), "{name}");
            let peak = left[10..]
                .iter()
                .chain(&right[10..])
                .map(|x| x.abs())
                .fold(0., f64::max);
            assert!(peak < 1e-6, "{name} {peak}");
        }
    }
}

#[test]
fn console_x3_mono_detects_both_polarities() {
    let d = find("ConsoleX3Mono");
    let mut params: Vec<_> = d.params.iter().map(|p| p.default).collect();
    params[8..12].copy_from_slice(&[0., 0., 0., 0.75]);
    params[13] = 0.5;
    let mut p = load_small(d);
    for render in [Vst3::process, Vst3::process_f32] {
        for rate in [44100., 96000., 192000.] {
            p.reset();
            // Partial compression mixes the detector gain back into the
            // direct signal. On a negative input that gain used to grow.
            for _ in 0..8 {
                let mut l = [-0.5; 1024];
                let mut r = [0.5; 1024];
                render(&mut p, rate, &params, &mut l, &mut r);
                for (x, y) in l.into_iter().zip(r) {
                    assert!((x + y).abs() < 1e-6 && x.abs() < 1.0, "left {x}, right {y}");
                }
                assert!(r[1023] > 0.1);
            }
            // The identical probe reaches both channels after the previous
            // opposite-polarity step has left both conversion windows.
            let end = 2 * d.latency_at(rate) as usize;
            let mut l = vec![0.001; end + 1];
            let mut r = l.clone();
            render(&mut p, rate, &params, &mut l, &mut r);
            assert!(
                (l[end] - r[end]).abs() < 1e-6 && l[end].abs() < 0.001,
                "{rate} {} {}",
                l[end],
                r[end]
            );
        }
    }
}

#[test]
fn dynamics_starts_at_unity_before_the_detector_sees_a_sample() {
    for (name, controls) in [
        ("Dynamics3", [0.25, 0., 0.5, 1.]),
        ("Dynamics3Mono", [0.25, 0., 0.5, 1.]),
        ("Dynamics4", [0.1, 1., 0., 0.5]),
        ("Dynamics4Mono", [0.1, 1., 0., 0.5]),
    ] {
        let mut p = load_small(find(name));
        for render in [Vst3::process, Vst3::process_f32] {
            for rate in [44_100., 192_000.] {
                p.reset();
                let mut l = [0.125; 8];
                let mut r = [-0.125; 8];
                render(&mut p, rate, &controls, &mut l, &mut r);
                for x in [l[0], -r[0]] {
                    assert!((0.124..0.126).contains(&x), "{name} first sample {x}");
                }
            }
        }
    }
}

#[test]
fn inverse_compression_forgets_old_gain_after_a_long_bypass() {
    for name in ["Dynamics3", "Dynamics3Mono", "ConsoleX3", "ConsoleX3Mono"] {
        let d = find(name);
        let mut p = load_small(d);
        let mut controls: Vec<_> = d.params.iter().map(|p| p.default).collect();
        let threshold = if name.starts_with("Console") {
            controls[13] = 0.5;
            8
        } else {
            0
        };
        controls[threshold..threshold + 4].copy_from_slice(&[0.25, 0., 0.5, 0.]);
        let grid = if threshold == 8 { 96000. } else { 44100. };
        for &rate in if threshold == 8 {
            &[44100., 96000., 192000.][..]
        } else {
            &[44100.][..]
        } {
            let delay = d.latency_at(rate) as usize;
            for render in [Vst3::process, Vst3::process_f32] {
                let mut probe = |warm, frames| {
                    let frames = (f64::from(frames) * rate / grid).round() as usize;
                    p.reset();
                    controls[threshold] = 0.25;
                    let warm_frames = (256. * rate / grid).round() as usize;
                    let mut l = vec![warm; warm_frames];
                    let mut r = l.clone();
                    for (x, y) in l.chunks_mut(1024).zip(r.chunks_mut(1024)) {
                        render(&mut p, rate, &controls, x, y);
                    }
                    controls[threshold] = 1.0;
                    for start in (0..frames).step_by(257) {
                        let n = (frames - start).min(257);
                        render(
                            &mut p,
                            rate,
                            &controls,
                            &mut [0.; 257][..n],
                            &mut [0.; 257][..n],
                        );
                    }
                    controls[threshold] = 0.25;
                    let mut l = vec![0.00125; delay + 1];
                    let mut r = l.clone();
                    render(&mut p, rate, &controls, &mut l, &mut r);
                    [l[delay], r[delay]]
                };
                let reference = probe(0., 128);
                let early = probe(0.875, 128);
                let middle = probe(0.875, 256);
                let late = probe(0.875, 512);
                for i in 0..2 {
                    assert!(
                        // The detector still releases at the same rate. The
                        // returning signal is one step into its 2 ms fade.
                        early[i] > reference[i] + 0.1 * (500. / grid)
                            && early[i] > middle[i]
                            && middle[i] > late[i],
                        "{name} {rate} release at 128, 256 and 512 frames: {early:?}, {middle:?}, {late:?}"
                    );
                }
                for gap in [2047, 2048, 8192] {
                    let hot = probe(0.875, gap);
                    let quiet = probe(0., gap);
                    for (x, y) in hot.into_iter().zip(quiet) {
                        assert!(
                            (x - y).abs() < 1e-6 && x.abs() < 0.002,
                            "{name} {rate} after {gap} frames: {x} vs {y}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn inverse_compression_keeps_silent_channels_quiet() {
    for name in ["Dynamics3", "Dynamics3Mono", "ConsoleX3", "ConsoleX3Mono"] {
        let d = find(name);
        let mut p = load_small(d);
        let mut controls: Vec<_> = d.params.iter().map(|p| p.default).collect();
        let threshold = if name.starts_with("Console") {
            controls[13] = 0.5;
            8
        } else {
            0
        };
        controls[threshold..threshold + 4].copy_from_slice(&[0.25, 0., 1., 0.]);
        for render in [Vst3::process, Vst3::process_f32] {
            for rate in [44_100., 96_000., 192_000.] {
                for [left, right] in [[0., 0.875], [0.875, 0.], [0., 0.]] {
                    p.reset();
                    if left == 0. && right == 0. {
                        render(
                            &mut p,
                            rate,
                            &controls,
                            &mut [0.875; 256],
                            &mut [0.875; 256],
                        );
                    }
                    for block in 0..16 {
                        let mut l = [left; 512];
                        let mut r = [right; 512];
                        render(&mut p, rate, &controls, &mut l, &mut r);
                        for (input, output) in [(left, &l), (right, &r)] {
                            if input == 0. {
                                // A warm strip still owes the last input and
                                // both FIR windows. Never skip an untouched side.
                                let drain = if block == 0 && left == 0. && right == 0. {
                                    2 * d.latency_at(rate) as usize
                                } else {
                                    0
                                };
                                assert!(
                                    output[drain..].iter().all(|x| x.abs() < 1e-7),
                                    "{name} noise at {rate} Hz"
                                );
                            } else {
                                assert!(
                                    output.iter().any(|x| x.abs() > 0.1),
                                    "{name} muted at {rate} Hz"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn touching_tape_or_threshold_bypass_does_not_replace_the_signal() {
    for (name, slot) in [
        ("ConsoleX3", 15),
        ("ConsoleX3Mono", 15),
        ("ConsoleX3", 8),
        ("ConsoleX3Mono", 8),
        ("Dynamics3", 0),
        ("Dynamics3Mono", 0),
    ] {
        let d = find(name);
        let mut p = load_small(d);
        let mut controls: Vec<_> = d.params.iter().map(|c| c.default).collect();
        let (active, off) = if slot == 15 {
            (1. / 1024., 0.)
        } else {
            (1023. / 1024., 1.)
        };
        for render in [Vst3::process, Vst3::process_f32] {
            p.reset();
            controls[slot] = active;
            let mut last = 0.;
            for _ in 0..8 {
                let mut l = [0.25; 1024];
                render(&mut p, 48000., &controls, &mut l, &mut [0.25; 1024]);
                last = l[1023];
            }
            assert!(last > 0.1);
            for setting in [off, active, off, active] {
                controls[slot] = setting;
                let mut l = [0.25];
                render(&mut p, 48000., &controls, &mut l, &mut [0.25]);
                assert!(
                    (l[0] - last).abs() < 0.003,
                    "{name} slot {slot}: {last} to {}",
                    l[0]
                );
                last = l[0];
            }
        }
    }
}

#[test]
fn tape_has_no_memory_of_an_attack_after_sustained_bypass() {
    for name in ["ConsoleX3", "ConsoleX3Mono"] {
        let d = find(name);
        let mut p = load_small(d);
        let mut controls: Vec<_> = d.params.iter().map(|c| c.default).collect();
        for rate in [48000., 96000., 192000.] {
            for render in [Vst3::process, Vst3::process_f32] {
                let mut probe = |level| {
                    p.reset();
                    controls[15] = 1.;
                    render(
                        &mut p,
                        rate,
                        &controls,
                        &mut [level; 1024],
                        &mut [level; 1024],
                    );
                    controls[15] = 0.;
                    for _ in 0..64 {
                        render(&mut p, rate, &controls, &mut [0.; 1024], &mut [0.; 1024]);
                    }
                    controls[15] = 1.;
                    let mut l = [0.25; 128];
                    let mut r = l;
                    render(&mut p, rate, &controls, &mut l, &mut r);
                    [l, r]
                };
                let clean = probe(0.);
                let aligned = d.latency_at(rate) as usize;
                assert!(
                    clean[0][aligned..].iter().copied().any(|x| x > 0.3),
                    "{name} at {rate}"
                );
                assert!(
                    clean[0][aligned] > 0.15,
                    "{name} at {rate}, {}",
                    clean[0][aligned]
                );
                assert_eq!(probe(1.), clean, "{name}");
            }
        }
    }
}
