//! A momentary change in the number of poles must preserve the filter
//! history, while a stage that has been idle through silence must stay quiet.
use super::{find, load, load_small};
use airwindows_catalog::CATALOG;
use airwindows_host::Vst3;

#[test]
fn restoring_filter_depth_does_not_replay_idle_stages() {
    let mut failures = Vec::new();
    for (name, indices) in [
        ("AngleEQ", &[3, 4, 5, 6][..]),
        ("ChimeyGuitar", &[0, 6, 7]),
        ("ChimeyGuitar2", &[0, 6, 7]),
        ("PointyGuitar", &[6, 7]),
        ("PunchyGuitar", &[6, 7]),
        ("PointyDeluxe", &[0]),
        ("PunchyDeluxe", &[0]),
    ] {
        let desc = CATALOG
            .iter()
            .find(|d| d.name == name)
            .expect("catalog entry");
        for &id in indices {
            for single in [false, true] {
                // Raise the reduced speaker cutoff at 192 kHz. These controls
                // scale exponentially with rate, so the same knob position
                // would otherwise give a tail longer than the silent interval.
                for (rate, reduced) in [(44_100.0, 0.25), (192_000.0, 0.65)] {
                    let mut processor = load(desc);
                    let mut params: Vec<_> = desc.params.iter().map(|p| p.default).collect();
                    if name == "AngleEQ" {
                        params.fill(1.0);
                        if id == 4 {
                            // The upper mid filter needs a nonzero lower residual.
                            params[5] = 0.6;
                        }
                    } else if name.ends_with("Guitar") || name.ends_with("Guitar2") {
                        params[7] = 0.6;
                    }
                    let mut peak = 0.0_f64;
                    // Feed two blocks with many stages active. Retire the outer
                    // stages for 16,384 silent samples, then reopen on silence.
                    for block in 0..69 {
                        params[id] = if (2..66).contains(&block) {
                            reduced
                        } else {
                            0.95
                        };
                        let mut left = [0.0; 256];
                        if block < 2 {
                            for (i, sample) in left.iter_mut().enumerate() {
                                *sample = 0.5 * (i as f64 * 0.024).sin();
                            }
                        }
                        let mut right = left.map(|x| -0.75 * x);
                        if single {
                            processor.process_f32(rate, &params, &mut left, &mut right);
                        } else {
                            processor.process(rate, &params, &mut left, &mut right);
                        }
                        for &sample in left.iter().chain(&right) {
                            assert!(sample.is_finite(), "{name}");
                            if block >= 65 {
                                peak = peak.max(sample.abs());
                            }
                        }
                    }
                    if peak > 2e-4 {
                        failures.push((name, id, single, rate, peak));
                    }
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "stale audio after reopening {failures:?}"
    );
}

// A few samples of inactivity should preserve feedback. A longer gap
// must not replay that feedback when a control is automated.
#[test]
fn restoring_filter_banks_after_silence_does_not_replay_stale_audio() {
    for (name, control) in [
        ("AngleFilter", "Stages"),
        ("AverMatrix", "Average"),
        ("AverMatrix", "Depth"),
        ("Creature", "Depth"),
        ("CrunchyGrooveWear", "Depth"),
        ("EverySlew", "Depth"),
        ("GrooveWear", "Dry/Wet"),
        ("Highpass2", "Poles"),
        ("Holt", "Poles"),
        ("Holt2", "Poles"),
        ("Lowpass2", "Poles"),
        ("Pear", "Stages"),
        ("Pear2", "Stages"),
        ("SlewSonic", "Brightness"),
        ("SubTight", "Steepness"),
        ("XBandpass", "Filter Depth"),
        ("XHighpass", "Filter Depth"),
        ("XLowpass", "Filter Depth"),
        ("XNotch", "Filter Depth"),
        ("XRegion", "Filter Depth"),
        ("ZBandpass", "Filter Depth"),
        ("ZBandpass2", "Filter Depth"),
        ("ZHighpass", "Filter Depth"),
        ("ZHighpass2", "Filter Depth"),
        ("ZLowpass", "Filter Depth"),
        ("ZLowpass2", "Filter Depth"),
        ("ZNotch", "Filter Depth"),
        ("ZNotch2", "Filter Depth"),
        ("ZRegion", "Filter Depth"),
        ("ZRegion2", "Filter Depth"),
    ] {
        let d = CATALOG.iter().find(|d| d.name == name).unwrap();
        let mut controls: Vec<_> = d.params.iter().map(|p| p.default).collect();
        let index = d.params.iter().position(|p| p.name == control).unwrap();
        for (i, p) in d.params.iter().enumerate() {
            match p.name {
                "Frequency" | "Target Frequency" | "First Frequency" | "Last Frequency"
                | "Highpass" | "Lowpass" | "Frequency Step" => controls[i] = 0.49,
                "Average" | "Wear" | "Slew" => controls[i] = 0.87,
                _ => {}
            }
        }
        for reduced in [0., 0.34] {
            let mut fx = load(d);
            controls[index] = 1.;
            let mut l = [0.125; 512];
            let mut r = [-0.0625; 512];
            // Finish on an edge so high-pass and low-pass sections both
            // have something in their delay registers.
            l[511] = -0.25;
            r[511] = 0.125;
            fx.process(44_100., &controls, &mut l, &mut r);
            controls[index] = reduced;
            fx.process(44_100., &controls, &mut [0.], &mut [0.]);
            for _ in 0..48 {
                l.fill(0.);
                r.fill(0.);
                fx.process(44_100., &controls, &mut l, &mut r);
            }
            controls[index] = 1.;
            l.fill(0.);
            r.fill(0.);
            fx.process(44_100., &controls, &mut l[..1], &mut r[..1]);
            fx.process(44_100., &controls, &mut l[1..], &mut r[1..]);
            assert!(
                l.into_iter().chain(r).all(|x| x.abs() < 1e-4),
                "{name} with {control} at {reduced}"
            );
        }
    }
}

#[test]
fn steepening_sub_tight_does_not_amplify_the_previous_decay() {
    for rate in [44_100., 192_000.] {
        for single in [false, true] {
            let mut fx = load(find("SubTight"));
            let mut render = |steep, l: &mut [f64], r: &mut [f64]| {
                let controls = [0.3, steep];
                if single {
                    fx.process_f32(rate, &controls, l, r);
                } else {
                    fx.process(rate, &controls, l, r);
                }
            };
            let mut l = std::array::from_fn::<_, 1024, _>(|i| {
                let time = (i as f64 - 1023.) / rate;
                (std::f64::consts::TAU * 54. * time).cos() * 0.0001
            });
            let mut r = l.map(|x| -x);
            render(0., &mut l, &mut r);
            l.fill(0.);
            r.fill(0.);
            render(1., &mut l, &mut r);
            let peak = l.into_iter().chain(r).map(f64::abs).fold(0., f64::max);
            assert!(peak < 0.0003, "{rate}, single {single}: {peak}");
        }
    }
}

#[test]
fn widening_an_average_reads_the_most_recent_samples() {
    let mut fx = load(find("AverMatrix"));
    let mut l = [0.25; 16];
    let mut r = [-0.125; 16];
    fx.process(44_100., &[1., 0., 1.], &mut l, &mut r);
    // Narrow to one tap, then restore all ten. The preceding nine
    // samples are still part of the input window during the short average.
    // Let the width settle at one tap before recording a new level.
    fx.process(44_100., &[0., 0., 1.], &mut [0.25; 128], &mut [-0.125; 128]);
    l.fill(0.125);
    r.fill(-0.25);
    fx.process(44_100., &[0., 0., 1.], &mut l, &mut r);
    fx.process(44_100., &[1., 0., 1.], &mut l, &mut r);
    assert!(l.iter().all(|x| (x - 0.125).abs() < 1e-15));
    assert!(r.iter().all(|x| (x + 0.25).abs() < 1e-15));
}

// CStrip and EQ advance the EQ reference while the bands are flat.
// CStrip2 advances it only when one of the bands is engaged.
#[test]
fn a_long_bypass_drops_the_previous_strip_history() {
    for d in [find("CStrip"), find("CStrip2"), find("EQ")] {
        let defaults: Vec<_> = d.params.iter().map(|p| p.default).collect();
        for (index, control) in d.params.iter().enumerate() {
            if !matches!(
                control.name,
                "Treble"
                    | "Mid"
                    | "Bass"
                    | "Lowpass"
                    | "Highpass"
                    | "Time Shift"
                    | "Compression"
                    | "Gate"
            ) {
                continue;
            }
            let mut active = defaults.clone();
            active[index] = if control.default == 1. { 0.6 } else { 0.8 };
            let run = |initial: f64| {
                let mut fx = load(d);
                let mut left = [initial; 1024];
                let mut right = [-initial; 1024];
                fx.process(44_100., &active, &mut left, &mut right);
                for _ in 0..4 {
                    left.fill(0.);
                    right.fill(0.);
                    fx.process(44_100., &defaults, &mut left, &mut right);
                }
                let input = if matches!(control.name, "Gate" | "Compression") {
                    0.25
                } else {
                    0.
                };
                left.fill(input);
                right.fill(-input);
                fx.process(44_100., &active, &mut left, &mut right);
                [left, right]
            };
            let previous = run(0.5);
            let fresh = run(0.);
            let delta = previous
                .iter()
                .flatten()
                .zip(fresh.iter().flatten())
                .map(|(x, y)| (x - y).abs())
                .fold(0., f64::max);
            assert!(delta < 1e-7, "{} {} leaked {delta}", d.name, control.name);
        }
    }
}

#[test]
fn c_strip_gate_opens_on_either_polarity_at_startup() {
    let d = find("CStrip");
    let mut p: Vec<_> = d.params.iter().map(|q| q.default).collect();
    p[7] = 0.5;
    let mut fx = load(d);
    for sign in [1., -1.] {
        fx.reset();
        let mut l = [sign * 0.25; 32];
        let mut r = [-sign * 0.25; 32];
        fx.process(44_100., &p, &mut l, &mut r);
        assert_eq!(l[0], sign * 0.25);
        assert_eq!(r[0], -sign * 0.25);
    }
}

#[test]
fn c_strip_lag_uses_recent_input_even_after_a_zero_setting() {
    let d = find("CStrip");
    let mut p: Vec<_> = d.params.iter().map(|q| q.default).collect();
    let mut fx = load(d);
    let mut left = [0.; 700];
    left[0] = 0.25;
    fx.process(44_100., &p, &mut left, &mut [0.; 700]);
    assert_eq!(left[0], 0.25);
    p[10] = 1.;
    let mut now = [-0.125];
    fx.process(44_100., &p, &mut now, &mut [0.]);
    // The incoming head reads the retained impulse on its first
    // frame. It reaches full level after the two-ms overlap.
    let fade = 500. / 44100.;
    assert_eq!(now, [0.25 * fade - 0.125 * (1. - fade)]);
    let mut after = [0.; 701];
    after[0] = 0.25;
    fx.process(44_100., &p, &mut after, &mut [0.; 701]);
    assert_eq!(after[700], 0.25);
}

#[test]
fn c_strip2_resumes_compression_without_switching_to_a_stale_eq_bank() {
    let d = find("CStrip2");
    let mut params: Vec<_> = d.params.iter().map(|p| p.default).collect();
    params[0] = 0.75;
    params[2] = 0.81;
    params[7] = 0.8;
    let mut fx = load(d);
    let mut l = [0.25; 1024];
    let mut r = [-0.125; 1024];
    fx.process(192_000., &params, &mut l, &mut r);
    // The EQ is still engaged but only one half-rate bank is updating.
    // Hold the bypass for 8192 design frames even on a 192 kHz host.
    params[7] = 0.;
    for _ in 0..(8usize * 192000).div_ceil(44100) {
        l.fill(0.);
        r.fill(0.);
        fx.process(192_000., &params, &mut l, &mut r);
    }
    params[7] = 0.8;
    l.fill(0.);
    r.fill(0.);
    fx.process(192_000., &params, &mut l, &mut r);
    assert!(l.into_iter().chain(r).all(|x| x.abs() < 1e-6));
}

fn exercise_sparse_depth(name: &str, axis: usize) {
    let desc = find(name);
    let mut controls: Vec<_> = desc
        .params
        .iter()
        .map(|parameter| parameter.default)
        .collect();
    controls[axis] = 1.;
    let mut p = load_small(desc);
    for process in [Vst3::process, Vst3::process_f32] {
        p.reset();
        let mut left =
            std::array::from_fn::<_, 1024, _>(|i| 0.19 * (i as f64 * 881.1 / 192_000.).sin());
        let mut right = left.map(|sample| 0.005 * sample);
        let live = std::array::from_fn::<_, 1024, _>(|i| 0.002 * (i as f64 * 0.025).cos());
        process(&mut p, 192_000., &controls, &mut left, &mut right);
        let mut peak = 0f64;
        // Opening for one frame prevents a timeout based only on
        // consecutive inactive frames. Keep the other channel active.
        for cycle in 0..96 {
            for (len, value) in [(1023, 0.), (1, 1.)] {
                controls[axis] = value;
                left[..len].fill(0.);
                right[..len].copy_from_slice(&live[..len]);
                process(
                    &mut p,
                    192_000.,
                    &controls,
                    &mut left[..len],
                    &mut right[..len],
                );
                if cycle >= 64 {
                    for x in &left[..len] {
                        assert!(x.is_finite());
                        peak = peak.max(x.abs());
                    }
                }
            }
        }
        left.fill(0.);
        right = live;
        process(&mut p, 192_000., &controls, &mut left, &mut right);
        assert!(peak < 2e-5, "{name} while switching {peak}");
        assert!(left.into_iter().all(|x| x.abs() < 2e-5), "{name} on return");
        assert!(
            right.into_iter().any(|x| x.abs() > 1e-5),
            "{name} lost live channel"
        );
    }
}

#[test]
fn brief_drive_pulses_allow_inactive_amp_stages_to_decay() {
    for name in [
        "ChimeyGuitar",
        "ChimeyGuitar2",
        "PointyDeluxe",
        "PunchyDeluxe",
    ] {
        exercise_sparse_depth(name, 0);
    }
}

#[test]
fn pulsing_fatter_cannot_replay_a_skipped_head_delay_slot() {
    exercise_sparse_depth("ToTape5", 2);
}

#[test]
fn stationary_chimey_guitar_speed_is_independent_of_block_size() {
    let desc = find("ChimeyGuitar");
    let mut controls: Vec<_> = desc
        .params
        .iter()
        .map(|parameter| parameter.default)
        .collect();
    controls[0] = 1.;
    let render = |size| {
        let mut p = load_small(desc);
        let mut l = (0..1024)
            .map(|i| 0.19 * (f64::from(i) * 881.1 / 192_000.).sin())
            .collect::<Vec<_>>();
        let mut r = l.clone();
        for (left, right) in l.chunks_mut(size).zip(r.chunks_mut(size)) {
            p.process(192_000., &controls, left, right);
        }
        l
    };
    for (i, (a, b)) in render(1024).into_iter().zip(render(53)).enumerate() {
        assert_eq!(a, b, "frame {i}");
    }
}

#[test]
fn reopening_the_desk_retires_only_long_idle_filters() {
    let name = "Channel9";
    // At 44.1 kHz Mackie uses both ultrasonic filters. Neve bypasses them.
    let on = &[1., 0.25, 1.];
    let off = [0., 0.25, 1.];
    for process in [Vst3::process, Vst3::process_f32] {
        for gap in [2047, 2048] {
            let mut fx = load_small(find(name));
            process(&mut fx, 44100., on, &mut [0.25], &mut [-0.125]);
            let mut left = [0.; 1024];
            let mut right = left;
            for n in [1024, gap - 1024] {
                left.fill(0.);
                right.fill(0.);
                process(&mut fx, 44100., &off, &mut left[..n], &mut right[..n]);
            }
            left.fill(0.);
            right.fill(0.);
            process(&mut fx, 44100., on, &mut left, &mut right);
            for (lane, level) in [(&left, 0.25), (&right, 0.125)] {
                assert!(lane.iter().all(|sample| sample.is_finite()), "{name}");
                let peak = lane.iter().copied().map(f64::abs).fold(0., f64::max);
                if gap < 2048 {
                    // The incoming filter is audible at 1/88.2 on its
                    // first frame. Its clipped impulse previously passed
                    // at full gain. Check the retained and faded tail.
                    assert!(
                        (0.05..0.065).contains(&(peak / level)),
                        "{name} short tail at {gap}: {peak}"
                    );
                } else {
                    assert!(peak < 1e-5, "{name} returned stale audio at {gap}: {peak}");
                }
            }
        }
    }
}

#[test]
fn personality_finishes_the_impulse_at_zero_and_never_replays_it() {
    for name in [
        "Apicolypse",
        "Calibre",
        "Elation",
        "Cider",
        "Crystal",
        "Luxor",
        "Neverland",
        "Precious",
    ] {
        for process in [Vst3::process, Vst3::process_f32] {
            let on = [1., 1. / 3., 1. / 3., 1.];
            let off = [1., 0., 1. / 3., 1.];
            for gap in [1, 32, 2047, 2048] {
                let mut fx = load(find(name));
                let [active, bypassed] = [on, off].map(|controls| {
                    fx.reset();
                    process(&mut fx, 44100., &on, &mut [0.25], &mut [-0.125]);
                    let mut l = vec![0.; gap + 128];
                    let mut r = l.clone();
                    process(&mut fx, 44100., &controls, &mut l[..gap], &mut r[..gap]);
                    process(&mut fx, 44100., &on, &mut l[gap..], &mut r[gap..]);
                    [l, r]
                });
                for (reference, actual) in active.iter().zip(bypassed) {
                    assert!(
                        actual[..33].iter().any(|x| x.abs() > 0.01),
                        "{name} lost its taps"
                    );
                    for (i, (a, b)) in reference.iter().zip(actual).enumerate() {
                        assert!(
                            (a - b).abs() < 1e-5,
                            "{name}, gap {gap}, frame {i}, {a} vs {b}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn one_frame_of_automation_cannot_wake_the_other_filter_bank() {
    for name in ["Highpass2", "Lowpass2"] {
        let on = &[0.5, 0.5, 0.25, 1.];
        let off = &[0.5, 0.5, 0., 1.];
        for process in [Vst3::process, Vst3::process_f32] {
            for first_bank in [true, false] {
                let mut fx = load_small(find(name));
                if !first_bank {
                    process(&mut fx, 44100., on, &mut [0.], &mut [0.]);
                }
                process(&mut fx, 44100., on, &mut [0.5, 0.], &mut [-0.25, 0.]);
                // The isolated active frame belongs to the bank that never
                // saw the impulse. The first bank misses 1,024 visits.
                process(&mut fx, 44100., off, &mut [0.; 1023], &mut [0.; 1023]);
                process(&mut fx, 44100., on, &mut [0.], &mut [0.]);
                process(&mut fx, 44100., off, &mut [0.; 1024], &mut [0.; 1024]);
                let mut left = [0.; 2];
                let mut right = left;
                process(&mut fx, 44100., on, &mut left, &mut right);
                assert!(
                    left.into_iter().chain(right).all(|x| x.abs() < 1e-6),
                    "{name} first bank={first_bank}: {left:?} {right:?}"
                );
            }
        }
    }
}

#[test]
fn chimey_compression_recovers_when_the_whole_stack_has_been_idle() {
    for (name, drive, level) in [("ChimeyGuitar", 1., 0.25), ("ChimeyGuitar2", 0.6, 0.4)] {
        for process in [Vst3::process, Vst3::process_f32] {
            let mut controls = [drive, 0.5, 0.5, 0.5, 0.5, 0.5, 1., 0., 0., 1.];
            let mut fx = load_small(find(name));
            let probe = |p: &mut Vst3<'static>, controls: &[f32]| {
                let mut l = [0.25];
                let mut r = [-0.25];
                process(p, 44100., controls, &mut l, &mut r);
                [l[0], r[0]]
            };
            // Match the first rising sample, including the depth fade.
            controls[0] = 0.;
            probe(&mut fx, &controls);
            controls[0] = drive;
            let fresh = probe(&mut fx, &controls);
            for gap in [2047, 2048] {
                fx.reset();
                let mut l: [f64; 1024] =
                    std::array::from_fn(|i| if i % 2 == 0 { level } else { -level });
                let mut r = l.map(|x| -x);
                process(&mut fx, 44100., &controls, &mut l, &mut r);
                controls[0] = 0.;
                for len in [1024, gap - 1024] {
                    l.fill(0.);
                    r.fill(0.);
                    process(&mut fx, 44100., &controls, &mut l[..len], &mut r[..len]);
                }
                controls[0] = drive;
                let restored = probe(&mut fx, &controls);
                for (start, end) in fresh.into_iter().zip(restored) {
                    if gap < 2048 {
                        let selected = 500. / 44100.;
                        assert!(
                            (start - end).abs() / selected > 0.01,
                            "{name} lost compression"
                        );
                    } else {
                        assert!(
                            (start - end).abs() < 1e-6,
                            "{name} fresh={start} restored={end}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn brief_cutoff_pulses_release_silent_poles_and_preserve_the_live_channel() {
    // At 44.1 kHz this puts the fractional depth halfway between
    // three and four poles. Keep the fourth active for 1 in 1,024 frames.
    let fourth = 1.0_f32 / 64.;
    let bass = fourth.sqrt().sqrt();
    for name in [
        "AngleEQ",
        "ChimeyGuitar",
        "ChimeyGuitar2",
        "PointyGuitar",
        "PunchyGuitar",
    ] {
        let guitar = [0., 0.5, 0.5, 0.5, 0.5, 0.5, 1., 0., 0., 1.];
        let cases: &[(usize, f32, &[f32])] = if name == "AngleEQ" {
            &[
                (3, fourth, &[0.5, 0., 0., 1., 1., 1., 1., 1.]),
                (4, fourth, &[0., 0.5, 0., 1., 1., 0., 1., 1.]),
                (5, bass, &[0., 0.5, 0., 1., 1., 1., 1., 1.]),
                (6, bass, &[0., 0., 0.5, 1., 1., 1., 1., 1.]),
            ]
        } else {
            &[(6, fourth, &guitar), (7, bass, &guitar)]
        };
        for &(id, active, controls) in cases {
            for process in [Vst3::process, Vst3::process_f32] {
                let mut p = load_small(find(name));
                let mut live = load_small(find(name));
                let mut params = controls.to_vec();
                let mut left = [0.; 1024];
                let mut right = [0.; 1024];
                let mut other = [0.; 1024];
                let mut reference = [0.; 1024];
                params[id] = active;
                for _ in 0..4 {
                    left.fill(0.25);
                    right.fill(-0.25);
                    other.fill(0.25);
                    reference.fill(-0.25);
                    process(&mut live, 44_100., &params, &mut other, &mut reference);
                    process(&mut p, 44_100., &params, &mut left, &mut right);
                }
                assert!(
                    left[1023].abs() > 1e-4,
                    "{name} cutoff {id} did not warm up"
                );
                // Only 1/88 of the returning fourth pole is audible on
                // a single-frame pulse. Check the tail relative to this
                // model's steady output, including the guitar gain.
                let warm = left[1023].abs();
                for pulse in 0..24 {
                    other.fill(0.25);
                    reference.fill(-0.25);
                    left.fill(0.);
                    right.fill(-0.25);
                    params[id] = 0.;
                    process(
                        &mut live,
                        44_100.,
                        &params,
                        &mut other[1..],
                        &mut reference[1..],
                    );
                    process(&mut p, 44_100., &params, &mut left[1..], &mut right[1..]);
                    params[id] = active;
                    process(
                        &mut live,
                        44_100.,
                        &params,
                        &mut other[..1],
                        &mut reference[..1],
                    );
                    process(&mut p, 44_100., &params, &mut left[..1], &mut right[..1]);
                    assert_eq!(right[0], reference[0], "{name} cutoff {id} pulse {pulse}");
                    if pulse < 2 {
                        assert!(
                            left[0].abs() > warm * 0.001,
                            "{name} cutoff {id} lost its short tail"
                        );
                    }
                }
                assert!(
                    left[0].abs() < 1e-6,
                    "{name} cutoff {id} replayed {}",
                    left[0]
                );
                assert!(
                    right[0].is_finite() && right[0].abs() > 1e-4,
                    "{name} cutoff {id} lost the live channel"
                );
            }
        }
    }
}

#[test]
fn distance_tracks_the_input_through_short_and_long_bypasses() {
    for name in ["FastDistance", "Ultralight", "Ultralight2"] {
        let d = find(name);
        for render in [Vst3::process, Vst3::process_f32] {
            // Active poles keep following the input. Brief reversals
            // preserve a real tail, but returning just before the idle
            // timeout must not replay the last sample before bypass.
            for (rate, gap, quiet) in [
                (44_100., 1, false),
                (44_100., 2047, true),
                (44_100., 2048, true),
                (192_000., 16, false),
                (192_000., 2047, true),
                (192_000., 2048, true),
            ] {
                for distance in [0.15, 1.] {
                    let mut p = load_small(d);
                    // Listen to the direct path in both rooms.
                    let mut controls = vec![0.; d.params.len()];
                    let slot = controls.len() - 1;
                    controls[slot] = distance;
                    render(
                        &mut p,
                        rate,
                        &controls,
                        &mut [0.5; 1024],
                        &mut [-0.25; 1024],
                    );
                    controls[slot] = 0.;
                    let mut remaining = gap;
                    while remaining > 0 {
                        let n = remaining.min(1024);
                        render(
                            &mut p,
                            rate,
                            &controls,
                            &mut [0.; 1024][..n],
                            &mut [-0.25; 1024][..n],
                        );
                        remaining -= n;
                    }
                    controls[slot] = distance;
                    let mut left = [0.; 256];
                    let mut right = [-0.25; 256];
                    render(&mut p, rate, &controls, &mut left, &mut right);
                    let peak = left.into_iter().map(f64::abs).fold(0., f64::max);
                    let pass = if quiet {
                        peak < 1e-6
                    } else if distance == 1. {
                        peak > 0.20
                    } else {
                        peak > 0.01
                    };
                    assert!(
                        pass,
                        "{name} at {rate}, distance {distance}, gap {gap} returned {peak}"
                    );
                    assert!(
                        right.iter().all(|x| (x + 0.25).abs() < 1e-6),
                        "{name} live channel at {rate}"
                    );
                }
            }
        }
    }
}

#[test]
fn holt_releases_bypassed_forecasts_only_on_the_quiet_channel() {
    let on = [0.15, 0.4, 1., 1., 1.];
    let off = [0.15, 0.4, 0., 1., 1.];
    for name in ["Holt", "Holt2"] {
        let d = find(name);
        for render in [Vst3::process, Vst3::process_f32] {
            // One frame only opens the first fraction of a pole.
            // Also allow the 2 ms depth ramp to reach the full forecast.
            for active in [1, 88] {
                let rest = 1024 - active;
                let mut p = load_small(d);
                let mut live = load_small(d);
                for _ in 0..16 {
                    for instance in [&mut p, &mut live] {
                        render(
                            instance,
                            44_100.,
                            &on,
                            &mut [0.25; 1024],
                            &mut [-0.25; 1024],
                        );
                    }
                }
                // Only the left channel has gone quiet. Compare the entire
                // active interval on the other side against a live reference.
                for pulse in 1..=16 {
                    render(
                        &mut p,
                        44_100.,
                        &off,
                        &mut vec![0.; rest],
                        &mut vec![-0.25; rest],
                    );
                    render(
                        &mut live,
                        44_100.,
                        &off,
                        &mut vec![0.25; rest],
                        &mut vec![-0.25; rest],
                    );
                    let mut left = vec![0.; active];
                    let mut right = vec![-0.25; active];
                    let mut reference = vec![-0.25; active];
                    render(&mut p, 44_100., &on, &mut left, &mut right);
                    render(
                        &mut live,
                        44_100.,
                        &on,
                        &mut vec![0.25; active],
                        &mut reference,
                    );
                    assert_eq!(right, reference, "{name} live channel at pulse {pulse}");
                    let peak = left.iter().map(|x| x.abs()).fold(0_f64, f64::max);
                    if pulse <= 2 {
                        let lower = if active == 1 { 4e-5 } else { 0.15 };
                        assert!(peak > lower, "{name} lost the tail at pulse {pulse}");
                    } else if pulse >= 4 {
                        assert!(peak < 1e-6, "{name} replayed {} at pulse {pulse}", peak);
                    }
                }
            }
        }
    }
}

// A one-frame visit resets the consecutive idle timer. Reach minimum
// depth in one frame too, then keep it there for another 1,023 frames.
fn pulsed_filter(name: &str, rate: f64, active: &[f32], axis: usize, third: std::ops::Range<f64>) {
    let mut bypass = active.to_vec();
    bypass[axis] = 0.0;
    quiet_returns(name, rate, active, &bypass, 256, third);
}

fn quiet_returns(
    name: &str,
    rate: f64,
    active: &[f32],
    bypass: &[f32],
    prime: usize,
    third: std::ops::Range<f64>,
) {
    let mut p = load_small(find(name));
    let mut reference = load_small(find(name));
    for render in [Vst3::process, Vst3::process_f32] {
        p.reset();
        reference.reset();
        let mut block = |controls: &[f32], level: f64, n: usize| {
            let mut l = [level; 1024];
            let mut r = [-0.125; 1024];
            let mut live = [0.125; 1024];
            let mut expected = r;
            render(&mut p, rate, controls, &mut l[..n], &mut r[..n]);
            render(
                &mut reference,
                rate,
                controls,
                &mut live[..n],
                &mut expected[..n],
            );
            assert_eq!(&r[..n], &expected[..n], "{name} changed the live side");
            assert!(l[..n].iter().all(|x| x.is_finite()));
            (
                l[..n].iter().map(|x| x.abs()).fold(0., f64::max),
                l[n - 1].abs(),
            )
        };
        block(active, 0.125, prime);
        // Compare the late return after the same duration, including
        // the 3.969 Hz Region filter at its minimum cutoff.
        let pulses = (64. * rate / 44100.).ceil() as usize;
        for pulse in 1..=pulses {
            block(bypass, 0., 1);
            block(bypass, 0., 1023);
            let (peak, _) = block(active, 0., if pulse == pulses { 1024 } else { 1 });
            if pulse == 3 {
                // Observe the one-frame pulse after its converter delay,
                // without holding the reopened section active any longer.
                let delay = find(name).latency_at(rate) as usize;
                let peak = if delay == 0 {
                    peak
                } else {
                    block(bypass, 0., delay).1
                };
                assert!(third.contains(&peak), "{name} third return {peak}");
            } else if pulse == pulses {
                assert!(peak < 1e-5, "{name} replayed {peak}");
            }
        }
    }
}

#[test]
fn native_hi_lo_preserves_the_short_tail_and_releases_the_quiet_side() {
    // Native 96 kHz was already the former design grid. At 192 kHz
    // the original cutoff law runs directly, so no delayed converter
    // peak is expected. Retain audible short history and quiet recovery.
    pulsed_filter("BiquadHiLo", 96_000., &[0.01, 0.], 0, 4.35e-5..4.36e-5);
    pulsed_filter("BiquadHiLo", 192_000., &[0.01, 0.], 0, 1e-7..1e-3);
}

#[test]
fn intermittent_bypass_preserves_the_short_tail_and_releases_the_quiet_side() {
    // The two millisecond brightness ramp keeps the 25 kHz stage
    // active long enough to drain its tail. Even the third pulse
    // should now be quiet. Check the short return separately in
    // changing_mute_with_bright_off_preserves_slew_sonic_filter_history.
    for rate in [44100., 96000., 192000.] {
        pulsed_filter("SlewSonic", rate, &[1., 1.], 1, 0.0..1e-5);
    }
    // Channel9 engages the pair on Mackie and bypasses it on Neve.
    pulsed_filter("Channel9", 44_100., &[1., 0., 1.], 0, 1e-6..0.0001);
}

#[test]
fn brief_pole_changes_release_the_idle_z_sections() {
    // At 44.1 kHz the third one-frame pulse is now only 1/1936
    // of the depth command. Check its first sample and then hold the
    // control for 32 frames to expose the surviving first-stage tail.
    // The C++ comparison ends before the dormant stages return. Those
    // histories expire in the port after 2,048 idle frames.
    for (name, third, peak) in [
        ("ZBandpass2", 3.62e-10..3.63e-10, 6.392_27e-5),
        ("ZLowpass2", 2.89e-10..2.90e-10, 5.054_81e-5),
        ("ZHighpass2", 1.50e-10..1.51e-10, 2.642_71e-5),
        ("ZNotch2", 3.75e-10..3.76e-10, 6.560_74e-5),
    ] {
        let active = [0.1, 0., 0.1, 1.];
        pulsed_filter(name, 44_100., &active, 3, third);
        let mut p = load_small(find(name));
        for render in [Vst3::process, Vst3::process_f32] {
            p.reset();
            let mut block = |controls: &[f32], x, n| {
                let mut l = [x; 1024];
                render(
                    &mut p,
                    44100.,
                    controls,
                    &mut l[..n],
                    &mut [-0.125; 1024][..n],
                );
                l[..n].iter().map(|v| v.abs()).fold(0., f64::max)
            };
            block(&active, 0.125, 256);
            for pulse in 1..=3 {
                block(&[0.1, 0., 0.1, 0.], 0., 1024);
                let value = block(&active, 0., if pulse == 3 { 32 } else { 1 });
                if pulse == 3 {
                    assert!((value - peak).abs() < 1e-9, "{name}: {value}");
                }
            }
        }
    }
    let region = [0.1, 0., 0., 1., 1.];
    // Depth now fades through zero like the Z filters above. The
    // full-history C++ response at the third pulse is 0.06438262
    // before the port's idle-stage expiry and 0.01806083 at 192 kHz.
    pulsed_filter("ZRegion2", 44_100., &region, 3, 0.06448..0.06449);
    pulsed_filter("ZRegion2", 192_000., &region, 3, 0.01806..0.01807);
}

#[test]
fn intermittent_strip_filters_release_stale_audio() {
    for name in ["CStrip", "CStrip2", "EQ"] {
        let d = find(name);
        let index = |label: &str| {
            d.params
                .iter()
                .position(|p| p.name == label)
                .expect("strip control")
        };
        let mut bypass: Vec<_> = d.params.iter().map(|p| p.default).collect();
        bypass[index("Bass Frequency")] = 0.;
        let cuts = ["Highpass", "Lowpass"];
        for label in ["Bass", "Treble", "Mid", cuts[0], cuts[1]] {
            let mut active = bypass.clone();
            active[index(label)] = if cuts.contains(&label) { 0.1 } else { 1. };
            // Third pulse after 1024-frame gaps, checked against both
            // corrected C++ methods. Observe the band itself, independent
            // of the old input guard (which used to exceed the bass tail).
            let third = match (name, label) {
                ("CStrip2", "Lowpass") => 4.02e-7..4.06e-7,
                ("CStrip" | "EQ", "Highpass") => 4.17e-7..4.23e-7,
                ("CStrip2", "Highpass") => 4.9e-10..5.0e-10,
                ("CStrip2", "Bass" | "Mid") => 3.32e-8..3.36e-8,
                (_, "Bass" | "Mid") => 3.24e-8..3.28e-8,
                ("CStrip2", "Treble") => 5.3e-13..5.4e-13,
                (_, "Treble") => 3.4e-11..3.5e-11,
                _ => 0.0..1e-23,
            };
            quiet_returns(name, 44_100., &active, &bypass, 1024, third);
        }
    }
}

#[test]
fn brief_returns_to_the_gate_and_compressor_do_not_hold_them_open() {
    for (name, control) in [
        ("CStrip", "Gate"),
        ("CStrip", "Compression"),
        ("CStrip2", "Compression"),
    ] {
        let d = find(name);
        let mut active: Vec<_> = d.params.iter().map(|p| p.default).collect();
        let index = d
            .params
            .iter()
            .position(|p| p.name == control)
            .expect("strip control");
        active[index] = if control == "Gate" { 0.5 } else { 1. };
        if control == "Compression" {
            active[index + 1] = 1.; // Compressor Speed
        }
        let mut bypass = active.clone();
        bypass[index] = 0.;
        let mut p = load_small(d);
        for render in [Vst3::process, Vst3::process_f32] {
            p.reset();
            let mut block = |params: &[f32], level: f64, frames: usize| {
                let mut l = [level; 1024];
                let mut r = [-level; 1024];
                render(&mut p, 44_100., params, &mut l[..frames], &mut r[..frames]);
                [l[0], r[0], l[1], r[1]]
            };
            let fresh = block(&active, 0.00125, 2);
            for _ in 0..8 {
                block(&active, 0.25, 1024);
            }
            for _ in 0..16 {
                block(&bypass, 0., 1024);
                block(&active, 0., 1);
            }
            let after = block(&active, 0.00125, 2);
            for (x, y) in after.into_iter().zip(fresh) {
                assert!(
                    (x - y).abs() < 1e-7,
                    "{name} {control} expected {y}, got {x}"
                );
            }
        }
    }
}
