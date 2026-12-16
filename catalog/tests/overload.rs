//! Compare overload behavior with the ordinary output paths.
#![forbid(unsafe_code)]
use airwindows_dsp::Effect;

fn run(
    effect: &mut dyn Effect,
    single: bool,
    rate: f64,
    params: &[f32],
    left: &mut [f64],
    right: &mut [f64],
) {
    if single {
        effect.process_f32(rate, params, left, right);
    } else {
        effect.process(rate, params, left, right);
    }
}

#[test]
fn point_center_recovers_dry_audio_immediately() {
    for single in [false, true] {
        for rate in [44_100., 192_000.] {
            for previous in [0., 1.] {
                let mut plugin = (rs_point::DESCRIPTOR.create)();
                run(
                    &mut *plugin,
                    single,
                    rate,
                    &[0.5, previous, 0.],
                    &mut [0.25; 192],
                    &mut [-0.5; 192],
                );
                let mut left = [0.25, 0., 0.375, -0.5];
                let mut right = [-0.5, 0.25, 0., 0.125];
                let dry = [left, right];
                run(
                    &mut *plugin,
                    single,
                    rate,
                    &[0.5, 0.5, 0.],
                    &mut left,
                    &mut right,
                );
                assert_eq!(
                    [left, right],
                    dry,
                    "single={single} rate={rate} previous={previous}"
                );
            }
        }
    }
}

#[test]
fn point_center_still_applies_input_trim() {
    for single in [false, true] {
        let mut plugin = (rs_point::DESCRIPTOR.create)();
        let mut left = [0.25; 256];
        let mut right = [-0.125; 256];
        run(
            &mut *plugin,
            single,
            44_100.,
            &[1., 0.5, 0.],
            &mut left,
            &mut right,
        );
        let trim = 10.0_f64.powf(12. / 20.);
        for (l, r) in left.into_iter().zip(right) {
            assert!((l - 0.25 * trim).abs() < 2e-7);
            assert!((r + 0.125 * trim).abs() < 2e-7);
        }
    }
}

#[test]
fn point_controls_expansion_before_the_first_transient_and_after_reset() {
    for single in [false, true] {
        for rate in [44_100., 96_000., 192_000.] {
            let mut plugin = (rs_point::DESCRIPTOR.create)();
            for speed in [0., 0.3, 0.5, 1.] {
                for _ in 0..2 {
                    let mut l = [0.25; 512];
                    let mut r = [-0.125; 512];
                    run(
                        &mut *plugin,
                        single,
                        rate,
                        &[0.5, 1., speed],
                        &mut l,
                        &mut r,
                    );
                    assert!(l[0] > 0.4 && r[0] < -0.2, "expansion must stay active");
                    assert!(l.iter().all(|&v| v > 0. && v <= 1.000_001), "left {}", l[0]);
                    assert!(
                        r.iter().all(|&v| (-0.500_001..0.).contains(&v)),
                        "right {}",
                        r[0]
                    );
                    plugin.reset();
                }
            }
        }
    }
}

#[test]
fn console_pre_bounds_stacked_gain_without_losing_clean_trim() {
    let desc = &rs_console_x2_pre::DESCRIPTOR;
    for single in [false, true] {
        for rate in [44_100., 192_000.] {
            let mut plugin = (desc.create)();
            let mut params = desc.params.iter().map(|p| p.default).collect::<Vec<_>>();
            params[0] = 1.;
            let mut l = [1.];
            let mut r = [-0.125];
            run(&mut *plugin, single, rate, &params, &mut l, &mut r);
            assert!((l[0] - 8.).abs() < 2e-6 && (r[0] + 1.).abs() < 2e-6);
            plugin.reset();
            params[2..6].fill(1.);
            params[10] = 0.;
            params[11] = 1.;
            params[16] = 1.;
            let mut l = [0.25];
            let mut r = [-0.25];
            run(&mut *plugin, single, rate, &params, &mut l, &mut r);
            assert!((8.0..=16.000_01).contains(&l[0]), "left {}", l[0]);
            assert!((-16.000_01..=-8.0).contains(&r[0]), "right {}", r[0]);
        }
    }
}

#[test]
fn point_one_frame_at_center_releases_both_alternating_detectors() {
    for single in [false, true] {
        for count in [191, 192] {
            let mut p = (rs_point::DESCRIPTOR.create)();
            run(
                &mut *p,
                single,
                44_100.,
                &[0.5, 1., 0.],
                &mut [0.25; 192][..count],
                &mut [-0.125; 192][..count],
            );
            run(
                &mut *p,
                single,
                44_100.,
                &[0.5, 0.5, 0.],
                &mut [0.25],
                &mut [-0.125],
            );
            let mut left = [0.25; 2];
            let mut right = [-0.125; 2];
            run(
                &mut *p,
                single,
                44_100.,
                &[0.5, 0.501, 0.],
                &mut left,
                &mut right,
            );
            for (l, r) in left.into_iter().zip(right) {
                assert!(
                    (l - 0.25).abs() < 1e-5 && (r + 0.125).abs() < 1e-5,
                    "single={single} count={count} l={l} r={r}"
                );
            }
        }
    }
}

#[test]
fn point_preserves_moderate_expansion() {
    for single in [false, true] {
        let mut p = (rs_point::DESCRIPTOR.create)();
        let mut left = [0.25];
        let mut right = [-0.125];
        run(
            &mut *p,
            single,
            44_100.,
            &[0.5, 0.6, 0.3],
            &mut left,
            &mut right,
        );
        // For a cold pair of envelope detectors the level cancels.
        let fast = 1.0 / (f64::from(0.3_f32) + 0.2).powi(7);
        let slow = fast / (2.001 - 2.0 * f64::from(0.6_f32));
        let gain = (1.0 + slow) / (1.0 + fast);
        assert!((left[0] - 0.25 * gain).abs() < 1e-7);
        assert!((right[0] + 0.125 * gain).abs() < 1e-7);
    }
}
