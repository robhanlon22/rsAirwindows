//! A host can split a buffer even when no controls change. Check the
//! processors whose histories or steady gains once depended on that split.
#![forbid(unsafe_code)]
use airwindows_dsp::Descriptor;
use std::f64::consts::TAU;

fn render(
    effect: &Descriptor,
    rate: f64,
    controls: &[f32],
    single: bool,
    block: usize,
) -> [Vec<f64>; 2] {
    let mut processor = (effect.create)();
    let mut left = vec![0.; 25 * 1024];
    let mut right = left.clone();
    for (index, (l, r)) in left.iter_mut().zip(&mut right).enumerate() {
        if (11 * 1024..12 * 1024).contains(&index) {
            continue;
        }
        let phase = TAU * index as f64 / rate;
        *l = 0.47 * (997. * phase).sin() + 0.13 * (251. * phase).cos();
        *r = 0.24 * (119. * phase).cos() - 0.33 * (2093. * phase).sin();
    }
    let mut process = |l: &mut [f64], r: &mut [f64]| {
        if single {
            processor.process_f32(rate, controls, l, r);
        } else {
            processor.process(rate, controls, l, r);
        }
    };
    // An identical first block lets intentional startup ramps finish.
    process(&mut left[..1024], &mut right[..1024]);
    for (l, r) in left[1024..]
        .chunks_mut(block)
        .zip(right[1024..].chunks_mut(block))
    {
        process(l, r);
    }
    [left, right]
}

fn check(effect: &Descriptor, rate: f64, controls: &[f32]) {
    for single in [false, true] {
        let expected = render(effect, rate, controls, single, 1024);
        for block in [1, 31, 257] {
            let actual = render(effect, rate, controls, single, block);
            for (channel, (reference, output)) in expected.iter().zip(&actual).enumerate() {
                for (i, (&a, &b)) in reference.iter().zip(output).enumerate() {
                    assert_eq!(
                        a, b,
                        "{} single={single} block={block} channel={channel} frame={i}",
                        effect.name
                    );
                }
            }
        }
    }
}

#[test]
fn ultrasonic_filter_keeps_its_history_between_calls() {
    check(&rs_purest_warm2::DESCRIPTOR, 192_000., &[0., 0.]);
}

#[test]
fn surge_keeps_tracking_the_detector_on_quiet_passages() {
    check(&rs_surge::DESCRIPTOR, 44_100., &[1., 1.]);
}

#[test]
fn surge_mono_keeps_both_detectors_running() {
    check(&rs_surge_mono::DESCRIPTOR, 44_100., &[1., 1.]);
}

#[test]
fn clipped_corners_can_continue_on_the_next_call() {
    check(&rs_one_corner_clip::DESCRIPTOR, 44_100., &[1.; 5]);
}

#[test]
fn fracture_does_not_modulate_steady_drive() {
    check(&rs_fracture2::DESCRIPTOR, 44_100., &[1.; 5]);
}

#[test]
fn reverb_feedback_keeps_the_previous_return_level() {
    check(
        &rs_k_cosmos::DESCRIPTOR,
        44_100.,
        &[0.5, 1., 0.5, 0.5, 0., 0.5],
    );
}

#[test]
fn one_corner_clip_passes_unclipped_samples_at_zero_db() {
    let desc = &rs_one_corner_clip::DESCRIPTOR;
    let controls = desc.params.iter().map(|p| p.default).collect::<Vec<_>>();
    for single in [false, true] {
        let mut plugin = (desc.create)();
        let mut l = [0.5, 0., -0.25];
        let mut r = [-0.25, 0.5, 0.];
        let input = [l, r];
        if single {
            plugin.process_f32(44100., &controls, &mut l, &mut r);
        } else {
            plugin.process(44100., &controls, &mut l, &mut r);
        }
        assert_eq!([l, r], input);
    }
}

#[test]
fn one_corner_clip_default_voicing_uses_the_golden_ratio() {
    let desc = &rs_one_corner_clip::DESCRIPTOR;
    let mut effect = (desc.create)();
    let controls = desc.params.iter().map(|p| p.default).collect::<Vec<_>>();
    let mut left = [0.25, 1.];
    let mut right = [-0.25, -1.];
    effect.process(44100., &controls, &mut left, &mut right);
    let voice = 0.6180339887498949;
    let expected = 0.25 * voice + f64::from(controls[1]) * (1. - voice);
    assert_eq!(left[1], expected);
    assert_eq!(right[1], -expected);
}

#[test]
fn changing_one_threshold_rearms_only_that_corner() {
    let mut effect = (rs_one_corner_clip::DESCRIPTOR.create)();
    let mut left = [0.25, 1.];
    let mut right = [-0.25, -1.];
    effect.process(44_100., &[1. / 3., 0.5, 0.5, 1., 1.], &mut left, &mut right);
    assert_eq!([left[1], right[1]], [0.25, -0.25]);
    let mut left = [0.4];
    let mut right = [-0.4];
    effect.process(
        44_100.,
        &[1. / 3., 0.75, 0.5, 1., 1.],
        &mut left,
        &mut right,
    );
    assert_eq!([left[0], right[0]], [0.4, -0.25]);
}

#[test]
fn a_real_drive_change_still_ramps_across_the_block() {
    let mut effect = (rs_fracture2::DESCRIPTOR.create)();
    let mut l = [0.125; 4];
    let mut r = [-0.125; 4];
    effect.process(44_100., &[0., 0., 0.5, 1., 1.], &mut l, &mut r);
    let expected = [0.75, 0.5, 0.25, 0.].map(|gain: f64| (gain * 0.125).sin());
    assert_eq!(l, expected);
    assert_eq!(r, expected.map(|x| -x));
}
