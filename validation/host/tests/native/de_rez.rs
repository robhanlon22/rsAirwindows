//! A long sample hold is different from switching a section out of the signal path.
use super::{Vst3, find, load_small};

#[test]
fn reactivating_one_section_does_not_restore_stale_audio() {
    for (name, base, rate, off) in [
        ("DeRez4", &[1., 1., 0., 1.][..], 1., 0.),
        ("DeRez5", &[1., 1., 0., 1., 0., 1.][..], 0.875, 1.),
    ] {
        let mut p = load_small(find(name));
        let bright = base.len() - 3;
        let bass = base.len() - 2;
        for (slot, on, bypass) in [(0, rate, off), (bright, 0.8125, 1.), (bass, 1., 0.)] {
            let mut params = base.to_vec();
            for render in [Vst3::process, Vst3::process_f32] {
                for gap in [2047, 2048] {
                    p.reset();
                    params[slot] = on;
                    render(&mut p, 44_100., &params, &mut [0.5], &mut [-0.5]);
                    params[slot] = bypass;
                    for frames in [1024, gap - 1024] {
                        render(
                            &mut p,
                            44_100.,
                            &params,
                            &mut [0.; 1024][..frames],
                            &mut [0.; 1024][..frames],
                        );
                    }
                    params[slot] = on;
                    let mut left = [0.; 16];
                    let mut right = left;
                    render(&mut p, 44_100., &params, &mut left, &mut right);
                    for lane in [left, right] {
                        assert!(lane.iter().all(|x| x.is_finite()));
                        let peak = lane.into_iter().map(f64::abs).fold(0., f64::max);
                        if gap == 2047 && slot != bright {
                            // The slow clocks retain their last capture. The
                            // period-one brightness filter tracks silence.
                            // Both reducers and the bass filters open
                            // over 2 ms. At 44.1 kHz the first nonzero
                            // retained sample has at least 1/89 weight.
                            let weight = 1. / 89.;
                            assert!(
                                peak > 0.1 * weight,
                                "{name} slot {slot} lost the tail: {peak}"
                            );
                        } else {
                            assert!(peak < 1e-6, "{name} slot {slot} replayed {peak}");
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn slow_downrez_still_holds_the_current_capture() {
    for render in [Vst3::process, Vst3::process_f32] {
        let mut p = load_small(find("DeRez4"));
        let active = [1., 1., 0., 1.];
        render(&mut p, 44_100., &active, &mut [0.5], &mut [-0.5]);
        // Fewer than one capture over this entire interval. DownRez
        // remains active, so the last captured sample still contributes.
        for _ in 0..4 {
            render(
                &mut p,
                44_100.,
                &[0.01, 1., 0., 1.],
                &mut [0.; 1024],
                &mut [0.; 1024],
            );
        }
        let mut left = [0.];
        let mut right = left;
        render(&mut p, 44_100., &active, &mut left, &mut right);
        // The next crossing keeps the accumulated fraction of a cycle.
        let phase = 4096. / 999999.;
        let held = 1. - phase;
        assert!((left[0] - held).abs() < 1e-6 && (right[0] + held).abs() < 1e-6);
    }
}

#[test]
fn derez5_resumes_with_a_fresh_capture_interval() {
    for render in [Vst3::process, Vst3::process_f32] {
        let mut p = load_small(find("DeRez5"));
        // Start a long adaptive interval and bypass its clock during processing.
        render(
            &mut p,
            44_100.,
            &[0.25, 0., 0., 1., 0., 1.],
            &mut [0.5],
            &mut [-0.5],
        );
        for _ in 0..2 {
            render(
                &mut p,
                44_100.,
                &[1., 1., 0., 1., 0., 1.],
                &mut [0.; 1024],
                &mut [0.; 1024],
            );
        }
        let mut left = [0.25, 0.125];
        let mut right = left.map(|x| -x);
        render(
            &mut p,
            44_100.,
            &[0.875, 1., 0., 1., 0., 1.],
            &mut left,
            &mut right,
        );
        // The resumed wet clock is empty, then plays the first input.
        for (i, (dry, wet)) in [(0.25, 0.), (0.125, 0.25)].into_iter().enumerate() {
            let mix = (i + 1) as f64 * 500. / 44100.;
            let expected = dry * (1. - mix) + wet * mix;
            assert!((left[i] - expected).abs() < 1e-6 && (right[i] + expected).abs() < 1e-6);
        }
    }
}

#[test]
fn brightness_tracks_polarity_and_bass_can_touch_zero_for_one_frame() {
    for name in ["DeRez4", "DeRez5"] {
        let d = find(name);
        let mut p = load_small(d);
        let defaults: Vec<_> = d.params.iter().map(|c| c.default).collect();
        let bright = defaults.len() - 3;
        let bass = bright + 1;
        for render in [Vst3::process, Vst3::process_f32] {
            // Check both the old host-scaled threshold and the new
            // sqrt(0.75) crossing on the fixed capture clock.
            for (slot, active, other) in [
                (bright, 886. / 1024., 887. / 1024.),
                (bright, 898. / 1024., 899. / 1024.),
                (bass, 0.5, 0.),
            ] {
                p.reset();
                let mut params = defaults.clone();
                params[slot] = active;
                let mut last = 0.;
                for _ in 0..8 {
                    let mut left = [0.25; 1024];
                    render(&mut p, 48000., &params, &mut left, &mut [-0.25; 1024]);
                    last = left[1023];
                }
                let (frames, x) = if slot == bright {
                    (251, -0.25)
                } else {
                    (1, 0.25)
                };
                params[slot] = other;
                let mut left = [x; 251];
                render(
                    &mut p,
                    48000.,
                    &params,
                    &mut left[..frames],
                    &mut [-x; 251][..frames],
                );
                if slot == bass {
                    assert!((left[0] - last).abs() < 0.005);
                }
                params[slot] = active;
                let mut returned = [x; 16];
                render(&mut p, 48000., &params, &mut returned, &mut [-x; 16]);
                assert!(
                    (returned[0] - left[frames - 1]).abs() < 0.005,
                    "{name} slot {slot}"
                );
                if slot == bright {
                    assert!(returned.iter().all(|&v| v < -0.2));
                }
            }
        }
    }
}

#[test]
fn one_tick_interpolation_keeps_the_same_time_at_every_rate() {
    for (name, params, gain) in [
        ("DeRez4", &[1., 1., 0., 1.][..], 2.),
        ("DeRez5", &[0.875, 1., 0., 1., 0., 1.][..], 1.),
    ] {
        let mut fx = load_small(find(name));
        for hz in [44100., 48000., 88199., 88200., 96000., 176400., 192000.] {
            for render in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                for i in 1..=256 {
                    let clock = f64::from(i) * 44100. / hz;
                    let mut l = [clock / 512.];
                    let mut r = [-l[0]];
                    render(&mut fx, hz, params, &mut l, &mut r);
                    let expected = (clock - 1.).max(0.) * gain / 512.;
                    for x in [l[0], -r[0]] {
                        assert!(
                            (x - expected).abs() < 1e-6,
                            "{name} {hz} frame {i} got {x} vs {expected}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn adaptive_intervals_count_direction_changes_in_design_samples() {
    let mut fx = load_small(find("DeRez5"));
    for rate in [44100., 48000., 88199., 88200., 96000., 176400., 192000.] {
        for render in [Vst3::process, Vst3::process_f32] {
            fx.reset();
            // A rising ramp sets Trim to five ticks on the first turn.
            // After that the maximum interval is eight ticks. The
            // captures at t = 1, 6, 14, 22, ... lie on the ramp.
            let dt = 44100. / rate;
            let mut left: Vec<_> = (1..=512).map(|i| f64::from(i) * dt / 512.).collect();
            let mut right = left.clone();
            for (a, b) in left.chunks_mut(7).zip(right.chunks_mut(7)) {
                render(&mut fx, rate, &[0.5, 0.75, 0., 1., 0., 1.], a, b);
            }
            for (i, (l, r)) in left.into_iter().zip(right).enumerate() {
                let t = (i + 1) as f64 * dt;
                let expected = if t < 1. {
                    0.
                } else if t < 6. {
                    (t - 1.) / 5.
                } else if t < 14. {
                    1. + (t - 6.) * 5. / 8.
                } else {
                    t - 8.
                };
                for x in [l, r] {
                    assert!(
                        (x - expected / 512.).abs() < 1e-6,
                        "{rate} Hz at {t} got {}",
                        x * 512.
                    );
                }
            }
        }
    }
}
