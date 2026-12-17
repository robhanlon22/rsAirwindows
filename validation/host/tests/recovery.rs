//! Targeted AU and VST3 renders. Initialize Core Audio in a separate
//! process from the catalog-wide VST3 tests and register each AU once.
#![forbid(unsafe_code)]

use airwindows_catalog::CATALOG;
use airwindows_dsp::Metadata;
use airwindows_host::{AudioUnit, Vst3};

#[test]
fn moving_crossovers_decay_after_the_source_stops() {
    for name in ["SmoothEQ", "SmoothEQ2"] {
        let d = CATALOG
            .iter()
            .find(|d| d.name == name)
            .expect("registered crossover");
        let unit = AudioUnit::load(d).expect("load AU");
        check_crossover_tail(d, &unit, None);
        if name == "SmoothEQ2" {
            for low in [0., 0.015] {
                check_crossover_tail(d, &unit, Some(low));
            }
        }
    }
}

fn check_crossover_tail(d: &Metadata, unit: &AudioUnit<'_>, close_to: Option<f32>) {
    let name = d.name;
    let mut vst = Vst3::with_capacity(d, 1024).expect("load VST3");
    for rate in [44_100., 192_000.] {
        let mut au = unit.start(rate).expect("start AU");
        for single in [false, true] {
            vst.reset();
            let mut pos = 0;
            for block in 0..128 {
                let (controls, frames) = if let Some(low) = close_to {
                    // Boost Bass and close both low frequency controls at note-off.
                    let low = if block < 16 { 0.5 } else { low };
                    ([0.5, 0.5, 0.5, 1., 0.5, 0.5, low, low], 1024)
                } else {
                    // Keep moving the cutoffs throughout the silent tail.
                    let controls = std::array::from_fn(|i| ((block + i) % 2) as f32);
                    let frames = if block < 32 {
                        [1, 2, 5, 17, 127, 1024, 256, 512][block % 8]
                    } else {
                        1024
                    };
                    (controls, frames)
                };
                let params = &controls[..d.params.len()];
                let mut left = [0.; 1024];
                let mut right = left;
                if block < 16 {
                    for i in 0..frames {
                        left[i] = if close_to.is_some() || pos % 97 < 48 {
                            0.125
                        } else {
                            -0.125
                        };
                        right[i] = if pos % 21 < 13 { -left[i] } else { left[i] };
                        pos += 1;
                    }
                }
                if single {
                    let (mut a, mut b) = (left, right);
                    au.process(params, &mut a[..frames], &mut b[..frames])
                        .expect("render AU");
                    vst.process_f32(rate, params, &mut left[..frames], &mut right[..frames]);
                    assert_eq!(left, a, "{name} AU left block {block}");
                    assert_eq!(right, b, "{name} AU right block {block}");
                } else {
                    vst.process(rate, params, &mut left[..frames], &mut right[..frames]);
                }
                let limit = if block >= 96 { 1e-5 } else { 10. };
                assert!(
                    left[..frames]
                        .iter()
                        .chain(&right[..frames])
                        .all(|x| x.abs() < limit),
                    "{name} at {rate}, close to {close_to:?}, block {block}"
                );
            }
        }
        au.close().expect("close AU");
    }
}
