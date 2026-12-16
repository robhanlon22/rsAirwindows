//! Check envelope memory independently of the comparison fixtures.
#![forbid(unsafe_code)]
use airwindows_dsp::Effect;

fn render(
    effect: &mut dyn Effect,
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
        let mut effect = (rs_power_sag::DESCRIPTOR.create)();
        let mut left = vec![0.25; 8192];
        let mut right = vec![-0.25; 8192];
        render(&mut *effect, single, &[0.5, 0.], &mut left, &mut right);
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
        let mut effect = (rs_power_sag2::DESCRIPTOR.create)();
        let mut left = vec![0.5; 32769];
        let mut right = vec![-0.25; 32769];
        render(&mut *effect, single, &[1., 1.], &mut left, &mut right);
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
        let mut effect = (rs_power_sag2::DESCRIPTOR.create)();
        let mut left = vec![0.5; 16_384];
        let mut right = vec![-0.25; 16_384];
        render(&mut *effect, single, &[0., 1.], &mut left, &mut right);
        // Each range takes effect on the first new frame.
        for range in [0.8f32, 1.0, 0.125, 0., 0.5, 0.99999, 1.] {
            let length = (f64::from(range).powf(4.) * 16383.).floor() + 1.;
            let gain = 1. / length.sqrt();
            let mut l = [0.5];
            let mut r = [-0.25];
            render(&mut *effect, single, &[range, 1.], &mut l, &mut r);
            assert!(
                (l[0] - gain.min(0.5)).abs() < 1e-6 && (r[0] + gain.min(0.25)).abs() < 1e-6,
                "{range}: {l:?} {r:?}"
            );
        }
        left.fill(f64::from(f32::MAX));
        right.fill(-16.0);
        render(&mut *effect, single, &[1., 1.], &mut left, &mut right);
        left.fill(0.5);
        right.fill(-0.25);
        render(&mut *effect, single, &[1., 1.], &mut left, &mut right);
        assert!((left[16383] - 1. / 128.).abs() < 1e-6);
        assert!((right[16383] + 1. / 128.).abs() < 1e-6);
    }
}

#[test]
fn brass_rider_releases_after_dry_playback_without_reversing_polarity() {
    for single in [false, true] {
        for wet in [0., 0.01, 1.] {
            let mut effect = (rs_brass_rider::DESCRIPTOR.create)();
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
                render(&mut *effect, single, &[0.5, wet], &mut left, &mut right);
            }
            // Both averaging windows are empty now. Thresh at zero
            // prevents the quiet probe from triggering the detector.
            left.fill(0.001);
            right.fill(-0.001);
            render(&mut *effect, single, &[0., 1.], &mut left, &mut right);
            for x in left.iter().chain(&right) {
                assert!(x.abs() < 1e-7, "wet {wet}, single={single} produced {x}");
            }
        }
    }
}
