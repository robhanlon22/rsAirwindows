//! Finite signals at the limits of a float host. Never route these tests to audio hardware.
#![forbid(unsafe_code)]

use airwindows_catalog::CATALOG;
use airwindows_dsp::{Descriptor, Effect};

fn find(name: &str) -> &'static Descriptor {
    CATALOG
        .iter()
        .find(|d| d.name == name)
        .expect("effect in catalog")
}

fn render(
    processor: &mut dyn Effect,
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
    let mut gain = (find("BitShiftGain").create)();
    for single in [false, true] {
        let mut l = [peak, 0.5, -peak];
        let mut r = [-0.125, peak / 65536., 0.125];
        render(&mut *gain, single, 44100., &[1.], &mut l, &mut r);
        let boosted = if single { 0. } else { peak * 65536. };
        assert_eq!(l, [boosted, 32768., -boosted]);
        assert_eq!(r, [-8192., peak, 8192.]);
    }
}

#[test]
fn float_dither_keeps_the_top_finite_value() {
    let peak = f64::from(f32::MAX);
    let mut dither = (find("DitherFloat").create)();
    for single in [false, true] {
        let mut l = [peak; 129];
        let mut r = [-peak; 129];
        render(&mut *dither, single, 192000., &[1., 1.], &mut l, &mut r);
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
        "FastDistance2",
        "Ultralight",
        "Ultralight2",
        "Ultralight3",
    ] {
        let d = find(name);
        let params: Vec<_> = d.params.iter().map(|c| c.default).collect();
        for single in [false, true] {
            let mut actual = (d.create)();
            let mut expected = (d.create)();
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
                render(&mut *actual, single, 44100., &params, &mut l, &mut r);
                render(
                    &mut *expected,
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
        let mut effect = (d.create)();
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
                    render(&mut *effect, single, rate, params, &mut l, &mut r);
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
