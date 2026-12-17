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

#[test]
fn both_polarities_recover_after_a_long_rest() {
    for name in ["ButterComp", "ButterComp2", "CStrip", "CStrip2"] {
        let d = CATALOG
            .iter()
            .find(|d| d.name == name)
            .expect("registered compressor");
        let unit = AudioUnit::load(d).expect("load AU");
        let mut vst = Vst3::with_capacity(d, 1024).expect("load VST3");
        let mut on: Vec<_> = d.params.iter().map(|p| p.default).collect();
        for (param, value) in d.params.iter().zip(&mut on) {
            if matches!(param.name, "Compres" | "Compress" | "CompSpd") {
                *value = 1.;
            }
        }
        for single in [true, false] {
            let mut au = unit.start(44_100.).expect("start AU");
            vst.reset();
            let render = |controls: &[f32], level: f64, n: usize| {
                let mut l = [-level; 1024];
                let mut r = [level; 1024];
                if single {
                    let (mut a, mut b) = (l, r);
                    au.process(controls, &mut a[..n], &mut b[..n])
                        .expect("render AU");
                    vst.process_f32(44_100., controls, &mut l[..n], &mut r[..n]);
                    assert_eq!(&l[..n], &a[..n], "{name} AU left");
                    assert_eq!(&r[..n], &b[..n], "{name} AU right");
                } else {
                    vst.process(44_100., controls, &mut l[..n], &mut r[..n]);
                }
                assert!(l[..n].iter().chain(&r[..n]).all(|x| x.is_finite()));
                [l[0], r[0], l[1], r[1]]
            };
            check_compression(d, &on, render);
            au.close().expect("close AU");
        }
    }
}
fn check_compression(
    d: &Metadata,
    on: &[f32],
    mut render: impl FnMut(&[f32], f64, usize) -> [f64; 4],
) {
    let name = d.name;
    let butter = name.starts_with("Butter");
    let fresh = render(on, 0.00125, 2);
    for _ in 0..if butter { 64 } else { 8 } {
        render(on, 0.25, 1024);
    }
    for _ in 0..if butter { 256 } else { 16 } {
        render(on, 0., 1024);
    }
    let after = render(on, 0.00125, 2);
    for (x, y) in after.into_iter().zip(fresh) {
        assert!((x - y).abs() < 1e-7, "{name} expected {y}, got {x}");
    }
    let mut slow = on.to_vec();
    if let Some(i) = d.params.iter().position(|p| p.name == "CompSpd") {
        slow[i] = 0.;
    }
    let uncharged = render(&slow, 0.125, 2);
    if butter {
        for _ in 0..64 {
            render(on, 0.25, 1024);
        }
        // Turning Compress down during a sustained note should
        // release the previous reduction without a gain step.
        let mut off = on.to_vec();
        off[0] = 0.;
        let first = render(&off, 0.125, 1024);
        assert!(first[0].abs() < 0.1 && first[1].abs() < 0.1);
        for _ in 0..5 {
            render(&off, 0.125, 1024);
        }
        for x in render(&off, 0.125, 2) {
            assert!((x.abs() - 0.125).abs() < 1e-7, "{name} at zero {x}");
        }
    } else if name == "CStrip" {
        let mut closed = on.to_vec();
        closed[7] = 0.5; // Gate
        for _ in 0..16 {
            render(&closed, 0.25, 1024);
        }
        for _ in 0..48 {
            render(&closed, 0.001, 1024);
        }
        for (x, y) in render(on, 0.00125, 2).into_iter().zip(fresh) {
            assert!((x - y).abs() < 1e-7, "gate {x} vs {y}");
        }
    } else if name == "CStrip2" {
        let mut ringing = on.to_vec();
        ringing[5] = 0.01; // LowCap
        for _ in 0..128 {
            render(&ringing, 0.25, 1024);
        }
        for _ in 0..8 {
            for x in render(&ringing, 0., 1024) {
                assert!((1e-5..1e-4).contains(&x.abs()), "capacitor tail {x}");
            }
        }
    }
    // At minimum strip speed a hard overload still holds
    // substantial gain reduction after 32,768 quiet frames.
    for _ in 0..64 {
        render(&slow, 4., 1024);
    }
    for _ in 0..32 {
        render(&slow, 0., 1024);
    }
    let charged = render(&slow, 0.125, 2);
    for (x, y) in charged.into_iter().zip(uncharged) {
        assert!(x.abs() < y.abs() * 0.75, "{name} early release {x} vs {y}");
    }
}

#[test]
fn aura_retunes_without_exciting_its_feedback() {
    let d = CATALOG
        .iter()
        .find(|d| d.name == "Aura")
        .expect("registered Aura");
    let unit = AudioUnit::load(d).expect("load AU");
    let mut vst = Vst3::with_capacity(d, 1024).expect("load VST3");
    for rate in [44_100., 192_000.] {
        let mut au = unit.start(rate).expect("start AU");
        for single in [false, true] {
            for (a, b, n, m) in [
                ([1., 1.], [0.5, 1.], 4, 3),
                ([1., 1.], [1., 0.], 5, 57),
                ([1., 0.], [0.8, 0.], 50, 5),
            ] {
                vst.reset();
                au.reset().expect("reset AU");
                let mut render = |params: [f32; 2], frames: usize, impulse: f64| {
                    let mut l = [0.; 1024];
                    let mut r = l;
                    l[0] = impulse;
                    r[0] = -impulse;
                    if single {
                        let (mut x, mut y) = (l, r);
                        au.process(&params, &mut x[..frames], &mut y[..frames])
                            .expect("render AU");
                        vst.process_f32(rate, &params, &mut l[..frames], &mut r[..frames]);
                        assert_eq!(&x[..frames], &l[..frames], "AU left");
                        assert_eq!(&y[..frames], &r[..frames], "AU right");
                    } else {
                        vst.process(rate, &params, &mut l[..frames], &mut r[..frames]);
                    }
                    let out = l[..frames].iter().chain(&r[..frames]);
                    assert!(out.clone().all(|x| x.is_finite()));
                    out.map(|x| x.abs()).fold(0., f64::max)
                };
                for _ in 0..256 {
                    assert!(render(a, n, 0.) < 1e-5, "{a:?} for {n} frames");
                    assert!(render(b, m, 0.) < 1e-5, "{b:?} for {m} frames");
                }
                assert!((0.01..0.1).contains(&render([1., 1.], 1, 0.25)));
                for _ in 0..64 {
                    render([1., 0.], 1024, 0.);
                }
                assert!(render([1., 1.], 1024, 0.) < 1e-5);
            }
        }
        au.close().expect("close AU");
    }
}
