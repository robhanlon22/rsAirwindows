use super::{Offline, check_formats, check_rates};

#[test]
fn pitch_delay_needs_an_input_to_start_regenerating() {
    check_formats("PitchDelay", |host| {
        for (initial, regen, pulse_level) in
            [(1., 1., 0.), (0.9, 0.9, 0.), (0., 1., 0.), (1., 1., 1e-6)]
        {
            host.reset();
            let mut peak = 0_f64;
            let seconds = 7;
            let mut elapsed = 0;
            let rate = host.rate as usize;
            while elapsed < rate * seconds {
                let n = 1024.min(rate - elapsed % rate);
                let mut l = [0.; 1024];
                let mut r = l;
                if elapsed == 0 {
                    l[..16].fill(pulse_level);
                }
                let feedback = if elapsed < rate { initial } else { regen };
                host.render(&[1., feedback, 0.5, 0., 0.5, 1.], &mut l[..n], &mut r[..n]);
                assert!(r[..n].iter().all(|s| s.abs() < 1e-7));
                for x in &l[..n] {
                    peak = peak.max(x.abs());
                }
                elapsed += n;
            }
            if pulse_level == 0. {
                assert!(peak < 1e-7, "silence grew to {peak}");
            } else {
                assert!(
                    peak > 0.1,
                    "real input did not regenerate at {} Hz",
                    host.rate
                );
            }
        }
    });
}

#[test]
fn shortening_bright_ambience2_cannot_amplify_the_previous_cluster() {
    check_formats("BrightAmbience2", |host| {
        for impulse_amplitude in [0., 1e-6] {
            for (step, length, blocks) in [(1, 0.185, 4096), (16, 0.3, 4096)] {
                host.reset();
                let mut peak = 0_f64;
                for i in 0..blocks {
                    let mut l = [0.; 16];
                    let mut r = l;
                    if i == 0 {
                        l[0] = impulse_amplitude;
                    }
                    let size = if i == 0 || i % 2 == 1 { length } else { 0. };
                    let feedback = if i == 0 { 0. } else { 1. };
                    host.render(&[0., size, feedback, 1.], &mut l[..step], &mut r[..step]);
                    for x in l.into_iter().chain(r) {
                        peak = peak.max(x.abs());
                    }
                }
                if impulse_amplitude == 0. {
                    if host.au.is_some() {
                        assert!(
                            peak < 1e-7,
                            "silence exceeded dither at {peak} with {step}-frame edits"
                        );
                    } else {
                        assert_eq!(peak, 0.);
                    }
                } else {
                    assert!(
                        (1e-7..1e-5).contains(&peak),
                        "impulse reached {peak} with {step}-frame edits"
                    );
                }
            }
        }
        shortening_a_cluster_preserves_the_polarity_of_the_first_echo(host);
    });
}

#[test]
fn bright_ambience3_only_builds_a_drone_from_audio() {
    check_formats("BrightAmbience3", |host| {
        if host.rate == 192_000. {
            check_closed_feedback(host, 0.03125, 0.03125, 0.185);
            return;
        }
        for (initial, impulse_amplitude) in [(1., 0.), (0., 0.), (1., 1e-6)] {
            host.reset();
            let mut peak = 0_f64;
            // Longer than ten seconds at 44.1 kHz.
            for block in 0..436 {
                let mut l = [0.; 1024];
                let mut r = l;
                if block == 0 {
                    l[0] = impulse_amplitude;
                }
                let feedback = if block < 43 { initial } else { 1. };
                host.render(&[0.006, 0.326, feedback, 1.], &mut l, &mut r);
                for x in l.into_iter().chain(r) {
                    peak = peak.max(x.abs());
                }
            }
            if impulse_amplitude == 0. {
                assert!(peak < 1e-7, "silence grew to {peak}");
            } else {
                assert!(peak > 1., "the drone did not develop, peak {peak}");
            }
        }
        for start in [0.006, 1.] {
            check_closed_feedback(host, start, 0.006, 0.326);
        }
    });
}

#[test]
fn mv_keeps_live_feedback_and_retires_bypassed_delays() {
    for name in ["MV", "MV2"] {
        check_rates(name, &[44_100., 192_000.], |host| {
            let period = if name == "MV2" {
                (host.rate / 44_100.) as usize
            } else {
                1
            };
            check_mv_bypass(host, period);
            for pulse_level in [0., 0.125] {
                host.reset();
                for block in 0..65 {
                    let mut l = [0.; 1024];
                    let mut r = l;
                    if block == 0 {
                        l[..4].fill(pulse_level);
                    }
                    let regen = if block == 64 { 0. } else { 1. };
                    host.render(&[0., 0.5, regen, 1., 1.], &mut l, &mut r);
                    assert!(r.iter().all(|s| s.abs() < 1e-7));
                    if pulse_level == 0. {
                        assert!(l.iter().all(|s| s.abs() < 1e-7));
                    } else if block == 63 {
                        assert!(l.iter().all(|s| s.abs() > 1e-3));
                    } else if block == 64 {
                        assert!(l[1023].abs() < 1e-7);
                    }
                }
            }
        });
    }
}

fn check_mv_bypass(host: &mut Offline<'_>, period: usize) {
    let enabled = [0.04, 1., 0., 1., 1.];
    let bypass = [0., 1., 0., 1., 1.];
    for gap in [2048 * period - 1, 2048 * period] {
        host.reset();
        host.render(&enabled, &mut [0.5; 4][..period], &mut [0.; 4][..period]);
        mv_peak(host, &bypass, gap);
        let peak = mv_peak(host, &enabled, 4096 * period);
        if gap < 2048 * period {
            assert!(
                (peak - 0.3678061253).abs() < 1e-6,
                "{gap} frames, peak {peak}"
            );
        } else {
            assert!(peak < 1e-7, "{gap} frames, peak {peak}");
        }
    }

    host.reset();
    host.render(&enabled, &mut [0.5; 4][..period], &mut [0.; 4][..period]);
    for _ in 0..64 {
        mv_peak(host, &bypass, 127 * period);
        mv_peak(host, &enabled, period);
    }
    let peak = mv_peak(host, &enabled, 4096 * period);
    assert!(peak < 1e-7, "sparse updates, peak {peak}");

    let mut sparse_return = |lead| {
        host.reset();
        mv_peak(host, &bypass, lead * period);
        host.render(&enabled, &mut [0.5; 4][..period], &mut [0.; 4][..period]);
        for _ in 0..25 {
            mv_peak(host, &bypass, 127 * period);
            mv_peak(host, &enabled, period);
        }
        mv_peak(host, &enabled, 4096 * period)
    };
    let immediate = sparse_return(0);
    let after_silence = sparse_return(1024);
    assert!(
        (immediate - after_silence).abs() < 1e-6,
        "first-use peaks {immediate} and {after_silence}"
    );

    let dark = [0.08, 0., 0., 1., 1.];
    host.reset();
    host.render(&dark, &mut [0.5; 4][..period], &mut [0.; 4][..period]);
    mv_peak(host, &[0.08, 1., 0., 1., 1.], 131072 * period);
    let peak = mv_peak(host, &dark, 4096 * period);
    assert!(peak < 1e-7, "damping returned {peak}");
}

fn mv_peak(host: &mut Offline<'_>, params: &[f32; 5], frames: usize) -> f64 {
    let mut peak = 0_f64;
    for start in (0..frames).step_by(1024) {
        let n = (frames - start).min(1024);
        let mut left = [0.; 1024];
        let mut right = left;
        host.render(params, &mut left[..n], &mut right[..n]);
        assert!(right[..n].iter().all(|x| x.abs() < 1e-7));
        for x in &left[..n] {
            peak = peak.max(x.abs());
        }
    }
    peak
}

#[test]
fn console5_releases_the_offset_after_an_overload() {
    for name in ["Console5Channel", "Console5DarkCh", "Console5Buss"] {
        check_formats(name, |host| {
            for (overload, floor) in [(4., 0.), (-4., 1. / 1073741824.), (f64::from(f32::MAX), 0.)]
            {
                host.reset();
                for block in 0..96 {
                    let mut l = [floor; 1024];
                    if block < 32 {
                        if overload > 4. {
                            if block == 31 {
                                l[1023] = overload;
                            }
                        } else {
                            l.fill(overload);
                        }
                    }
                    let mut r = l.map(|x| -x);
                    host.render(&[1.], &mut l, &mut r);
                    if block == 95 {
                        let peak = l.into_iter().chain(r).map(f64::abs).fold(0., f64::max);
                        assert!(peak < 1e-6, "{name} retained {peak} after {overload}");
                    }
                }
            }
        });
    }
}

#[test]
fn echojam_needs_a_source_for_a_sustained_return() {
    check_formats("Echojam", |host| {
        for (impulse_amplitude, delayed) in [(0., false), (0.25, false), (0., true), (0.25, true)] {
            host.reset();
            let mut peak = 0_f64;
            for block in 0..128 {
                let mut l = [0.; 1024];
                let mut r = l;
                if block == 0 {
                    l[0] = impulse_amplitude;
                }
                let regen = if delayed && block < 64 { 0. } else { 1. };
                host.render(&[0., regen, 1., 1.], &mut l, &mut r);
                if block >= 120 {
                    for x in l.into_iter().chain(r) {
                        peak = peak.max(x.abs());
                    }
                }
            }
            if impulse_amplitude == 0. || delayed {
                assert!(peak < 1e-7);
            } else {
                assert!(peak > 1e-5);
            }
        }
    });
}

fn shortening_a_cluster_preserves_the_polarity_of_the_first_echo(host: &mut Offline<'_>) {
    for input_level in [0.75, 0.875, -0.875, 1.25] {
        host.reset();
        host.render(
            &[0., 0.185, 0., 0.],
            &mut [input_level; 300],
            &mut [0.; 300],
        );
        host.render(&[0., 0.185, 1., 0.], &mut [0.], &mut [0.]);
        let mut right = [0.; 8];
        host.render(&[0., 0., 1., 1.], &mut [0.; 8], &mut right);
        let expected = (input_level * 17_f64.sqrt()).sin() / 18_f64.sqrt();
        assert!(
            (right[7] - expected).abs() < 1e-7,
            "{input_level} produced {}",
            right[7]
        );
    }
}

fn check_closed_feedback(host: &mut Offline<'_>, start: f32, next: f32, length: f32) {
    host.reset();
    for (position, regen, frames) in [(start, 0., host.rate as usize), (next, 1., 20_000)] {
        let mut done = 0;
        while done < frames {
            let count = (frames - done).min(1024);
            let mut l = [0.; 1024];
            let mut r = l;
            if regen == 0. && done == 0 {
                l[..4].fill(0.25);
            }
            host.render(
                &[position, length, regen, 1.],
                &mut l[..count],
                &mut r[..count],
            );
            if regen == 1. {
                let peak = l.into_iter().chain(r).map(f64::abs).fold(0., f64::max);
                if host.au.is_some() {
                    assert!(peak < 1e-7);
                } else {
                    assert_eq!(peak, 0.);
                }
            }
            done += count;
        }
    }
}

#[test]
fn short_buss_tracks_both_polarities_and_releases_at_center() {
    check_formats("ShortBuss", |host| {
        let mut peak = 0.0_f64;
        let rate = host.rate as usize;
        for start in (0..rate).step_by(1024) {
            let count = (rate - start).min(1024);
            let mut left: [f64; 1024] = std::array::from_fn(|i| {
                0.9 * ((start + i) as f64 * std::f64::consts::TAU * 220. / host.rate).sin()
            });
            let mut right = left.map(|x| -x);
            host.render(&[1.; 2], &mut left[..count], &mut right[..count]);
            for i in 0..count {
                peak = peak.max(left[i].abs()).max(right[i].abs());
            }
        }
        assert!((1.3..1.4).contains(&peak), "{} Hz peak {peak}", host.rate);
        for control in [0.5, 0.501] {
            for _ in 0..64 {
                host.render(&[control, 1.], &mut [0.; 1024], &mut [0.; 1024]);
            }
            let mut left = [0.25];
            let mut right = left;
            host.render(&[control, 1.], &mut left, &mut right);
            for value in [left[0], right[0]] {
                assert!((value - 0.25).abs() < 1e-6, "centered response {value}");
            }
            host.render(&[1.; 2], &mut [0.9; 1024], &mut [-0.9; 1024]);
        }
        // Even widely spaced peaks can drive reverse feedback.
        host.reset();
        for cycle in 0..64 {
            let x = if cycle % 2 == 0 { 34. } else { -34. };
            let mut left = [0.; 1024];
            left[0] = x;
            host.render(&[0., 1.], &mut left, &mut [0.; 1024]);
            assert!(
                (0.0..=2.000_001).contains(&(left[0] / x)),
                "cycle {cycle}, input {x}, output {}",
                left[0]
            );
            host.render(&[0., 1.], &mut [0.; 1024], &mut [0.; 1024]);
        }
    });
}
