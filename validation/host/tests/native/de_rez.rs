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
                            // DeRez4 and the bass filters open over 2 ms.
                            // The first retained sample has at least 1/89
                            // of its original weight at this rate.
                            let weight = if name == "DeRez5" && slot == 0 {
                                1.
                            } else {
                                1. / 89.
                            };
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
        assert!((left[0] - 1.).abs() < 1e-6 && (right[0] + 1.).abs() < 1e-6);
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
        assert!(left[0].abs() < 1e-6 && right[0].abs() < 1e-6);
        assert!((left[1] - 0.25).abs() < 1e-6 && (right[1] + 0.25).abs() < 1e-6);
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
            for slot in [bright, bass] {
                p.reset();
                let mut params = defaults.clone();
                let active = if slot == bright { 898. / 1024. } else { 0.5 };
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
                params[slot] = if slot == bright { 899. / 1024. } else { 0. };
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
