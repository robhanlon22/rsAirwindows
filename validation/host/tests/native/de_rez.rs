//! A long sample hold is different from switching a section out of the signal path.
use super::window;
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
        // The next crossing still keeps the accumulated fraction of
        // a cycle. The first fast tick changes trim and crossfades
        // from that slow point toward the new one-tick read.
        let phase = 4096. / 999999.;
        let old_trim = 999999. / 1000000.;
        let trim = old_trim + (0.5 - old_trim) / 88.;
        let held = (0.5 * phase * 87. + 0.5 * (1. - phase) / trim) / 88.;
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

// The conversion windows round the corners of a ramp. Predict the
// ideal design samples first, then compare at each actual host time.
fn check_ramp(name: &str, params: &[f32], gain: f64, adaptive: bool) {
    let d = find(name);
    let mut fx = load_small(d);
    for rate in [44100., 48000., 88199., 88200., 96000., 176400., 192000.] {
        let lag = d.latency_at(rate) as usize;
        let scale = rate / 44100.;
        let input: Vec<_> = (1..=512 + lag).map(|i| i as f64 / scale / 512.).collect();
        let design: Vec<_> = (0..512)
            .map(|i| window::sample(&input, f64::from(i) * scale, scale))
            .collect();
        let mut wet = vec![0.; 512];
        if adaptive {
            // The first turn requests five ticks. Subsequent captures
            // last eight ticks. Interpolate the original intervals,
            // including the first two changes of slope at t=1 and 6.
            let (mut earlier, mut current, mut start, mut length) = (0., design[0], 0, 5);
            for (i, y) in wet.iter_mut().enumerate() {
                if i == start + length {
                    earlier = current;
                    current = design[i];
                    start = i;
                    length = 8;
                }
                *y = earlier + (current - earlier) * (i - start) as f64 / length as f64;
            }
        } else {
            for (y, x) in wet[1..].iter_mut().zip(&design) {
                *y = x * gain;
            }
        }
        for render in [Vst3::process, Vst3::process_f32] {
            fx.reset();
            let mut left = input.clone();
            let mut right: Vec<_> = input.iter().map(|x| -x).collect();
            let block = if adaptive { 7 } else { 1 };
            for (l, r) in left.chunks_mut(block).zip(right.chunks_mut(block)) {
                render(&mut fx, rate, params, l, r);
            }
            assert_eq!(fx.latency() as usize, lag);
            for i in 0..512 {
                let expected = window::sample(&wet, i as f64 / scale, 1.);
                for x in [left[i + lag], -right[i + lag]] {
                    assert!(
                        (x - expected).abs() < 1e-6,
                        "{name} {rate} Hz at {i}, got {x} vs {expected}"
                    );
                }
            }
        }
    }
}

#[test]
fn one_tick_interpolation_keeps_the_same_time_at_every_rate() {
    check_ramp("DeRez4", &[1., 1., 0., 1.], 2., false);
    check_ramp("DeRez5", &[0.875, 1., 0., 1., 0., 1.], 1., false);
}

#[test]
fn adaptive_intervals_count_direction_changes_in_design_samples() {
    check_ramp("DeRez5", &[0.5, 0.75, 0., 1., 0., 1.], 1., true);
}
