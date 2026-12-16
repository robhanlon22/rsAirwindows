//! A momentary change in the number of poles must preserve the filter
//! history, while a stage that has been idle through silence must stay quiet.
#![forbid(unsafe_code)]

use airwindows_catalog::CATALOG;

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
                    let mut processor = (desc.create)();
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
fn restoring_filter_banks_after_silence_does_not_repeat_a_note() {
    for (name, control) in [
        ("AngleFilter", "Poles"),
        ("AverMatrix", "Average"),
        ("AverMatrix", "Depth"),
        ("Creature", "Depth"),
        ("CrunchyGrooveWear", "Apply"),
        ("EverySlew", "Depth"),
        ("GrooveWear", "Dry/Wet"),
        ("Highpass2", "Poles"),
        ("Holt", "Poles"),
        ("Holt2", "Poles"),
        ("Lowpass2", "Poles"),
        ("Pear", "Poles"),
        ("Pear2", "Poles"),
        ("SlewSonic", "Bright"),
        ("SubTight", "Steep"),
        ("XBandpass", "Nuke"),
        ("XHighpass", "Nuke"),
        ("XLowpass", "Nuke"),
        ("XNotch", "Nuke"),
        ("XRegion", "Nuke"),
        ("ZBandpass", "Poles"),
        ("ZBandpass2", "Poles"),
        ("ZHighpass", "Poles"),
        ("ZHighpass2", "Poles"),
        ("ZLowpass", "Poles"),
        ("ZLowpass2", "Poles"),
        ("ZNotch", "Poles"),
        ("ZNotch2", "Poles"),
        ("ZRegion", "Poles"),
        ("ZRegion2", "Poles"),
    ] {
        let d = CATALOG.iter().find(|d| d.name == name).unwrap();
        let mut controls: Vec<_> = d.params.iter().map(|p| p.default).collect();
        let index = d.params.iter().position(|p| p.name == control).unwrap();
        for (i, p) in d.params.iter().enumerate() {
            match p.name {
                "Freq" | "First" | "Last" | "Hipass" | "Lowpass" | "bitFreq" => controls[i] = 0.49,
                "Average" | "Wear" | "Slew" => controls[i] = 0.87,
                _ => {}
            }
        }
        for reduced in [0., 0.34] {
            let mut fx = (d.create)();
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
            let mut fx = (rs_sub_tight::DESCRIPTOR.create)();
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
    let mut fx = (rs_aver_matrix::DESCRIPTOR.create)();
    let mut l = [0.25; 16];
    let mut r = [-0.125; 16];
    fx.process(44_100., &[1., 0., 1.], &mut l, &mut r);
    // Narrow to one tap, then restore all ten. The preceding nine
    // samples are still part of the input window during the short average.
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
    for d in [
        &rs_c_strip::DESCRIPTOR,
        &rs_c_strip2::DESCRIPTOR,
        &rs_eq::DESCRIPTOR,
    ] {
        let defaults: Vec<_> = d.params.iter().map(|p| p.default).collect();
        for (index, control) in d.params.iter().enumerate() {
            if !matches!(
                control.name,
                "Treble"
                    | "Mid"
                    | "Bass"
                    | "Lowpass"
                    | "Hipass"
                    | "LowCap"
                    | "HiCap"
                    | "TimeLag"
                    | "Compres"
                    | "Gate"
            ) {
                continue;
            }
            let mut active = defaults.clone();
            active[index] = if control.default == 1. { 0.6 } else { 0.8 };
            let run = |initial: f64| {
                let mut fx = (d.create)();
                let mut left = [initial; 1024];
                let mut right = [-initial; 1024];
                fx.process(44_100., &active, &mut left, &mut right);
                for _ in 0..4 {
                    left.fill(0.);
                    right.fill(0.);
                    fx.process(44_100., &defaults, &mut left, &mut right);
                }
                let input = if matches!(control.name, "Gate" | "Compres") {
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
    let d = &rs_c_strip::DESCRIPTOR;
    let mut p: Vec<_> = d.params.iter().map(|q| q.default).collect();
    p[7] = 0.5;
    let mut fx = (d.create)();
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
    let d = &rs_c_strip::DESCRIPTOR;
    let mut p: Vec<_> = d.params.iter().map(|q| q.default).collect();
    let mut fx = (d.create)();
    let mut left = [0.; 700];
    left[0] = 0.25;
    fx.process(44_100., &p, &mut left, &mut [0.; 700]);
    assert_eq!(left[0], 0.25);
    p[10] = 1.;
    let mut now = [0.];
    fx.process(44_100., &p, &mut now, &mut [0.]);
    assert_eq!(now, [0.25]);
}

#[test]
fn c_strip2_resumes_compression_without_switching_to_a_stale_eq_bank() {
    let d = &rs_c_strip2::DESCRIPTOR;
    let mut params: Vec<_> = d.params.iter().map(|p| p.default).collect();
    params[0] = 0.75;
    params[2] = 0.81;
    params[7] = 0.8;
    let mut fx = (d.create)();
    let mut l = [0.25; 1024];
    let mut r = [-0.125; 1024];
    fx.process(192_000., &params, &mut l, &mut r);
    // The EQ is still engaged, but only one half-rate bank is updating.
    params[7] = 0.;
    for _ in 0..8 {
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
