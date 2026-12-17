use super::{Offline, check_rates};

#[test]
fn infinity_damping_edits_do_not_amplify_silence() {
    for name in ["Infinity", "Infinity2"] {
        check_rates(name, &[44_100.], |host| {
            let second = name == "Infinity2";
            let blocks = if second { 16_384 } else { 87_382 };
            for hit in [0., 1e-6] {
                host.reset();
                let mut peak = 0_f64;
                for i in 0..blocks {
                    let mut left = [0.; 3];
                    if i == 0 {
                        left[0] = hit;
                    }
                    let mut right = [0.; 3];
                    let damping = if i % 2 == 0 { 1. } else { 0. };
                    let params: &[f32] = if second {
                        &[1., 0., damping, 0., 1., 1.]
                    } else {
                        &[1., damping, 0., 1.]
                    };
                    host.render(params, &mut left, &mut right);
                    for x in left.into_iter().chain(right) {
                        peak = peak.max(x.abs());
                    }
                }
                assert!(peak < 1e-6, "{name} grew to {peak} after {hit}");
                if hit != 0. {
                    assert!(peak > 5e-8);
                }
            }
            if second {
                check_wrap(host);
                check_room_history(host);
            }
        });
    }
}

// At this length line H reaches the adjacent slot on the last
// frame. Shrinking the room skips that slot on the next frame.
fn check_wrap(host: &mut Offline<'_>) {
    host.reset();
    let mut left = [0.; 48];
    left[47] = 1.;
    host.render(&[1., 1., 0., 0., 0., 1.], &mut left, &mut [0.; 48]);
    for cycle in 0..256 {
        let mut l = [0.; 47];
        host.render(&[1., 0., 0., 0., 0., 1.], &mut l, &mut [0.; 47]);
        let mut last = [0.];
        host.render(&[1., 0.015, 1., 0., 0., 1.], &mut last, &mut [0.]);
        if cycle == 0 {
            assert!(last[0] > 0.003);
        }
        if cycle > 64 {
            assert!(l.into_iter().chain(last).all(|x| x.abs() < 1e-6));
        }
    }
}

fn check_room_history(host: &mut Offline<'_>) {
    for (pause, damping, allpass) in [
        (40, 0., 0.),
        (15840, 0., 0.),
        (15839, 1., 0.),
        (16384, 0., 1.),
        (16384, 1., 1.),
    ] {
        host.reset();
        let mut left = [0.; 80];
        let n = if allpass == 1. || pause == 40 { 80 } else { 48 };
        left[n - 1] = 1.;
        let open = [1., 1., damping, allpass, 0., 1.];
        host.render(&open, &mut left[..n], &mut [0.; 80][..n]);
        for i in (0..pause).step_by(1024) {
            let count = (pause - i).min(1024);
            host.render(
                &[1., 0., damping, allpass, 0., 1.],
                &mut [0.; 1024][..count],
                &mut [0.; 1024][..count],
            );
        }
        let mut peak = 0_f64;
        for _ in 0..16 {
            let mut l = [0.; 1024];
            let mut r = l;
            host.render(&open, &mut l, &mut r);
            for x in l.into_iter().chain(r) {
                peak = peak.max(x.abs());
            }
        }
        if pause == 40 {
            assert!(peak > 0.3);
        } else {
            assert!(peak < 1e-6, "old room returned {peak}");
        }
    }
}
