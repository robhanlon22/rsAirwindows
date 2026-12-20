//! Finite signals at the limits of a float host. Never route these tests to audio hardware.
use super::{find, load_small};
use airwindows_host::Vst3;

use airwindows_catalog::CATALOG;

fn render(
    processor: &mut Vst3<'_>,
    single: bool,
    rate: f64,
    params: &[f32],
    l: &mut [f64],
    r: &mut [f64],
) {
    if single {
        processor.process_f32(rate, params, l, r);
    } else {
        processor.process(rate, params, l, r);
    }
}

#[test]
fn narrowing_silences_only_the_unrepresentable_output() {
    let peak = f64::from(f32::MAX);
    let mut gain = load_small(find("BitShiftGain"));
    for single in [false, true] {
        let mut l = [peak, 0.5, -peak];
        let mut r = [-0.125, peak / 65536., 0.125];
        render(&mut gain, single, 44100., &[1.], &mut l, &mut r);
        let boosted = if single { 0. } else { peak * 65536. };
        assert_eq!(l, [boosted, 32768., -boosted]);
        assert_eq!(r, [-8192., peak, 8192.]);
    }
}

#[test]
fn float_dither_keeps_the_top_finite_value() {
    let peak = f64::from(f32::MAX);
    let mut dither = load_small(find("DitherFloat"));
    for single in [false, true] {
        let mut l = [peak; 129];
        let mut r = [-peak; 129];
        render(&mut dither, single, 192000., &[1., 1.], &mut l, &mut r);
        assert!(l.into_iter().all(|x| x == peak));
        assert!(r.into_iter().all(|x| x.is_finite() && x <= -peak * 0.99999));
    }
}

#[test]
fn rejected_spikes_leave_float_histories_identical_to_silence() {
    for name in [
        "Chorus",
        "ChorusEnsemble",
        "Ensemble",
        "DustBunny",
        "FastDistance",
        "FastDistance2",
        "Ultralight",
        "Ultralight2",
        "Ultralight3",
    ] {
        let d = find(name);
        let params: Vec<_> = d.params.iter().map(|c| c.default).collect();
        for single in [false, true] {
            let mut actual = load_small(d);
            let mut expected = load_small(d);
            for block in 0..64 {
                let mut l: [f64; 257] = std::array::from_fn(|i| 0.25 * (i as f64 * 0.13).sin());
                let mut r = l.map(|x| -x);
                let mut reference_l = l;
                if block == 1 {
                    for (i, sample) in l.iter_mut().enumerate() {
                        *sample = if i % 2 == 0 {
                            f64::from(f32::MAX)
                        } else {
                            -f64::from(f32::MAX)
                        };
                    }
                    reference_l.fill(0.);
                }
                let mut reference_r = r;
                render(&mut actual, single, 44100., &params, &mut l, &mut r);
                render(
                    &mut expected,
                    single,
                    44100.,
                    &params,
                    &mut reference_l,
                    &mut reference_r,
                );
                assert!(
                    l == reference_l && r == reference_r,
                    "{name} single={single} block={block}"
                );
            }
        }
    }
}

#[test]
fn maximum_finite_float_cannot_produce_invalid_host_samples() {
    let peak = f64::from(f32::MAX);
    for d in CATALOG {
        let mut effect = load_small(d);
        let defaults: Vec<_> = d.params.iter().map(|c| c.default).collect();
        let mut controls = defaults.clone();
        for single in [false, true] {
            for (rate, setting) in [(44100., 0.), (192000., 1.)] {
                effect.reset();
                controls.fill(setting);
                let mut l: [f64; 129] =
                    std::array::from_fn(|i| if i % 2 == 0 { peak } else { -peak });
                let mut r: [f64; 129] = std::array::from_fn(|i| if i < 64 { -peak } else { peak });
                for params in [&controls, &defaults] {
                    render(&mut effect, single, rate, params, &mut l, &mut r);
                    assert!(
                        l.iter().chain(&r).all(|x| x.is_finite()),
                        "{} single={single} rate={rate}",
                        d.name
                    );
                    l.fill(0.25);
                    r.fill(-0.25);
                }
            }
        }
    }
}

#[test]
fn float_subnormals_cannot_trigger_a_full_quantizer_step() {
    // At the coarsest DeRez setting, normal samples round away from zero.
    let mut left = [f64::from(f32::from_bits(1)); 256];
    let mut right = [-f64::from(f32::MIN_POSITIVE); 256];
    load_small(find("DeRez")).process_f32(48_000.0, &[1.0, 0.0], &mut left, &mut right);
    assert!(left.iter().all(|x| x.abs() < f64::from(f32::EPSILON)));
    assert!(right[255] < -0.05, "a normal sample should still quantize");
}

#[test]
fn dither_float_blends_rounded_grids_without_sweeping_the_offset() {
    let mut fx = load_small(find("DitherFloat"));
    for single in [false, true] {
        for rate in [44100., 48000., 96000., 192000.] {
            fx.reset();
            let mut mix = 0.0_f64;
            for (bits, frames) in [(0., 64), (1., 27), (0., 11), (1., 400), (0., 400)] {
                let mut l = vec![0.25; frames];
                let mut r = vec![-0.125; frames];
                render(&mut fx, single, rate, &[bits, 0.], &mut l, &mut r);
                for (a, b) in l.iter().zip(r) {
                    mix = (mix + if bits == 1. { 500. } else { -500. } / rate).clamp(0., 1.);
                    // At exponent 32, both inputs round to 2^32, leaving 1 after subtraction.
                    let ease = |x: f64| 3. * x * x - 2. * x * x * x;
                    let weight = ease(ease(mix));
                    assert!((a - (0.25 + 0.75 * weight)).abs() < 1e-7);
                    assert!((b - (-0.125 + 1.125 * weight)).abs() < 1e-7);
                }
            }
        }
    }
}
