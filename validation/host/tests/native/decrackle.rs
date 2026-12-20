//! The detector follows the playback head as Window changes.
use super::{find, load_small};
use airwindows_host::Vst3;

#[test]
fn window_changes_never_move_the_audio_or_lose_the_first_sample() {
    let d = find("DeCrackle");
    let mut p = load_small(d);
    for process in [Vst3::process, Vst3::process_f32] {
        for (rate, delay) in [
            (44100., 99),
            (48000., 108),
            (88200., 198),
            (96000., 216),
            (132300., 297),
            (192000., 431),
        ] {
            for start in [0., 0.01, 0.5, 1.] {
                p.reset();
                // Below threshold, with Surface off, the output should
                // contain each original sample exactly once.
                let input: Vec<_> = (0..4096)
                    .map(|i| (f64::from((i * 7) % 1000) - 500.) * 0.0002 + 0.0001)
                    .collect();
                let mut left = input.clone();
                let mut right: Vec<_> = input.iter().map(|x| x * -0.5).collect();
                let mut cursor = 0;
                for (i, window) in [start, 0.001, 0.01, 0.5, 1., 0., 0.999949]
                    .into_iter()
                    .cycle()
                    .enumerate()
                {
                    let length = [1, 3, 17, 127, 513][i % 5];
                    let end = (cursor + length).min(left.len());
                    process(
                        &mut p,
                        rate,
                        &[0.5, window, 1., 0., 1.],
                        &mut left[cursor..end],
                        &mut right[cursor..end],
                    );
                    assert_eq!(p.latency() as usize, delay);
                    cursor = end;
                    if cursor == left.len() {
                        break;
                    }
                }
                for (i, (l, r)) in left.into_iter().zip(right).enumerate() {
                    let x = i.checked_sub(delay).map_or(0., |n| input[n]);
                    assert!(
                        (l - x).abs() < 2e-7 && (r + x * 0.5).abs() < 2e-7,
                        "{rate} Hz at {i}"
                    );
                }
            }
        }
    }
}

#[test]
fn restoring_surface_or_window_length_does_not_replay_stale_audio() {
    let mut p = load_small(find("DeCrackle"));
    for process in [Vst3::process, Vst3::process_f32] {
        for rate in [44100., 192000.] {
            for middle in [
                [0.5, 0., 1., 1., 1.],
                [0.5, 1., 1., 0., 1.],
                [0.5, 1., 1., 1., 0.],
            ] {
                p.reset();
                let normal = [0.5, 1., 1., 1., 1.];
                for _ in 0..4 {
                    process(&mut p, rate, &normal, &mut [0.1; 1024], &mut [-0.05; 1024]);
                }
                for _ in 0..16 {
                    process(&mut p, rate, &middle, &mut [0.; 1024], &mut [0.; 1024]);
                }
                let mut left = [0.; 1024];
                let mut right = left;
                process(&mut p, rate, &normal, &mut left, &mut right);
                assert!(left.into_iter().chain(right).all(|x| x.abs() < 1e-6));
            }
        }
    }
}

#[test]
fn surface_treats_both_polarities_as_equally_loud() {
    let mut p = load_small(find("DeCrackle"));
    for process in [Vst3::process, Vst3::process_f32] {
        for rate in [44100., 192000.] {
            let [a, b] = [0.125, -0.125].map(|peak| {
                p.reset();
                let mut left: [f64; 1024] =
                    std::array::from_fn(|i| peak * (i as f64 * 0.14 + 0.125).sin());
                process(
                    &mut p,
                    rate,
                    &[0.5, 0.5, 1., 1., 1.],
                    &mut left,
                    &mut [0.; 1024],
                );
                left
            });
            for (x, y) in a.into_iter().zip(b) {
                assert!((x + y).abs() < 2e-7, "{rate} Hz: {x} vs {y}");
            }
        }
    }
}

#[test]
fn maximum_window_attenuates_the_click_and_passes_the_later_pulse() {
    let mut p = load_small(find("DeCrackle"));
    for process in [Vst3::process, Vst3::process_f32] {
        for rate in [44100., 192000.] {
            let [removed, clean] = [0., 1.].map(|wet| {
                p.reset();
                let mut left = vec![0.; 8192];
                left[512] = 0.8;
                left[7168] = 0.02;
                for chunk in left.chunks_mut(1024) {
                    process(
                        &mut p,
                        rate,
                        &[0.5, 1., 0.6, 0., wet],
                        chunk,
                        &mut [0.; 1024],
                    );
                }
                left
            });
            let delay = p.latency() as usize;
            let click = 512 + delay;
            assert!(removed[click] > 0.3 && clean[click] < 0.5);
            assert!((removed[click] + clean[click] - 0.8).abs() < 2e-7);
            assert!(removed[7168 + delay].abs() < 1e-6);
            assert!((clean[7168 + delay] - 0.02).abs() < 2e-7);
        }
    }
}

#[test]
fn leaving_click_monitor_does_not_send_a_removed_click_through_surface() {
    let mut p = load_small(find("DeCrackle"));
    for process in [Vst3::process, Vst3::process_f32] {
        for rate in [44100., 96000., 192000.] {
            for window in [0., 0.5, 1.] {
                let [processed, monitored, returning] =
                    [(1., 1.), (0., 0.), (0., 1.)].map(|(wet, next)| {
                        p.reset();
                        let mut left = [0.; 1024];
                        let mut right = left;
                        left[32] = 0.8;
                        let after = 33 + find("DeCrackle").latency_at(rate) as usize;
                        process(
                            &mut p,
                            rate,
                            &[0.5, window, 0.6, 1., wet],
                            &mut left[..after],
                            &mut right[..after],
                        );
                        process(
                            &mut p,
                            rate,
                            &[0.5, window, 0.6, 1., next],
                            &mut left[after..],
                            &mut right[after..],
                        );
                        (left[after - 1], left[after..].to_vec())
                    });
                assert_ne!(processed.0, monitored.0);
                assert_eq!(returning.0, monitored.0);
                let mut monitor: f64 = 1.;
                for ((a, b), y) in processed.1.into_iter().zip(monitored.1).zip(returning.1) {
                    monitor = (monitor - 500. / rate).max(0.);
                    // The Surface state must be identical under both
                    // monitor settings. Only the output blend changes.
                    let expected = b * monitor + a * (1. - monitor);
                    if monitor > 0. {
                        assert!(
                            (y - expected).abs() < 2e-7,
                            "{rate} Hz at Window {window}, {y} vs {expected}"
                        );
                    } else {
                        assert_eq!(a, y, "{rate} Hz at Window {window}");
                    }
                }
            }
        }
    }
}
