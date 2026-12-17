use super::{Offline, check_formats};

#[test]
fn moving_crossovers_decay_after_the_source_stops() {
    for name in ["SmoothEQ", "SmoothEQ2"] {
        check_formats(name, |host| {
            check_crossover_tail(host, None);
            if name == "SmoothEQ2" {
                for low in [0., 0.015] {
                    host.reset();
                    check_crossover_tail(host, Some(low));
                }
            }
        });
    }
}

fn check_crossover_tail(host: &mut Offline<'_>, close_to: Option<f32>) {
    let name = host.desc.name;
    let rate = host.rate;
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
        let params = &controls[..host.desc.params.len()];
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

        host.render(params, &mut left[..frames], &mut right[..frames]);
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

#[test]
fn aura_retunes_without_exciting_its_feedback() {
    check_formats("Aura", |host| {
        for wet in [0., 0.01] {
            host.reset();
            host.render(&[1., 1.], &mut [0.25], &mut [-0.25]);
            let floor = 2.0_f64.powi(-30);
            for block in 0..64 {
                let mut left = [floor; 1024];
                let mut right = [0.; 1024];
                if block % 2 == 1 {
                    right[1023] = -floor;
                }
                host.render(&[1., wet], &mut left, &mut right);
                if block == 63 {
                    assert!(
                        left.iter().chain(&right).all(|x| x.abs() < 1e-5),
                        "ring at wet {wet}"
                    );
                }
            }
            let mut left = [floor; 1024];
            let mut right = [-floor; 1024];
            host.render(&[1., 1.], &mut left, &mut right);
            assert!(
                left.iter().chain(&right).all(|x| x.abs() < 1e-5),
                "ring on return from wet {wet}"
            );
        }
        for (a, b, n, m) in [
            ([1., 1.], [0.5, 1.], 4, 3),
            ([1., 1.], [1., 0.], 5, 57),
            ([1., 0.], [0.8, 0.], 50, 5),
        ] {
            host.reset();
            let mut render = |params: [f32; 2], frames: usize, impulse: f64| {
                let mut l = [0.; 1024];
                let mut r = l;
                l[0] = impulse;
                r[0] = -impulse;
                host.render(&params, &mut l[..frames], &mut r[..frames]);
                l[..frames]
                    .iter()
                    .chain(&r[..frames])
                    .map(|x| x.abs())
                    .fold(0., f64::max)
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
    });
}

#[test]
fn biquad2_sweeps_cannot_excite_resonance_from_silence() {
    super::check_formats("Biquad2", |host| {
        for (from, to) in [(1., 0.625), (0.625, 1.)] {
            host.reset();
            for block in 0..160 {
                let mut r = [0.; 1000];
                if block == 159 {
                    r[999] = 0.125;
                }
                host.render(&[from, 0., 1., 1., 1.], &mut [0.; 1000], &mut r);
            }
            for _ in 0..8 {
                let mut r = [0.; 1024];
                let mut l = r;
                host.render(&[to, 0., 1., 1., 1.], &mut l, &mut r);
                assert!(l.iter().all(|x| x.abs() < 1e-6));
                assert!(r.iter().all(|x| x.abs() < 0.025));
            }
        }
        if host.rate != 44_100. {
            return;
        }
        for mode in [0., 0.3, 0.6, 1.] {
            host.reset();
            for cycle in 0..2048 {
                for (length, cutoff) in [(7, 1.), (137, 0.)] {
                    let mut l = [0.; 137];
                    let mut r = l;
                    if cycle == 0 && length == 7 {
                        l[0] = 0.125;
                    }
                    host.render(
                        &[mode, cutoff, 1., 1., 1.],
                        &mut l[..length],
                        &mut r[..length],
                    );
                    assert!(r[..length].iter().all(|x| x.abs() < 1e-6));
                    if cycle > 1024 {
                        assert!(l[..length].iter().all(|x| x.abs() < 1e-6));
                    }
                }
            }
        }
    });
}
