//! Muted bands should release their audio while the filter is still warm.
use super::{Vst3, find, load_small};

#[test]
fn resonators_do_not_replay_the_attack_after_a_short_or_long_mute() {
    for (name, bands) in [("Air2", 3), ("Energy2", 8)] {
        let desc = find(name);
        let mut params: Vec<_> = desc.params.iter().map(|p| p.default).collect();
        let mut p = load_small(desc);
        for slot in 0..bands {
            for process in [Vst3::process, Vst3::process_f32] {
                for (hz, gap) in [
                    (44_100usize, 127usize),
                    (44_100, 512),
                    (44_100, 1024),
                    (44_100, 2047),
                    (96_000, 127),
                    (192_000, 127),
                    (44_100, 2048),
                    (96_000, 2047),
                    (96_000, 2048),
                    (132_300, 2048),
                    (192_000, 2048),
                ] {
                    let rate = hz as f64;
                    let latency = desc.latency_at(rate) as usize;
                    // The control at the center of the window applies
                    // to the design tick. Include edits in between.
                    let at = |tick: usize| tick * hz / 44100 - latency / 2;
                    let last = 128;
                    p.reset();
                    let mut render = |setting: f32, l: &mut [f64], r: &mut [f64]| {
                        params[slot] = setting;
                        process(&mut p, rate, &params, l, r);
                    };
                    let mut left = [0.; 1024];
                    let mut right = left;
                    left[at(last)] = 0.5;
                    right[at(last)] = -0.5;
                    let start = at(last + 1);
                    render(1., &mut left[..start], &mut right[..start]);
                    let end = at(last + gap + 1);
                    let mut release = [0_f64; 2];
                    let mut tick = last + 1;
                    let mut i = start;
                    while i < end {
                        let mut level = 0.5;
                        let n = if hz == 96000 {
                            if i == at(tick) {
                                tick += 1;
                            } else {
                                level = 1.;
                            }
                            1
                        } else {
                            (end - i).min(1024)
                        };
                        let mut l = [0.; 1024];
                        let mut r = l;
                        render(level, &mut l[..n], &mut r[..n]);
                        for (peak, samples) in release.iter_mut().zip([&l, &r]) {
                            for &y in &samples[..n] {
                                assert!(y.is_finite());
                                *peak = peak.max(y.abs());
                            }
                        }
                        i += n;
                    }
                    for peak in release {
                        assert!(
                            peak > 0.01,
                            "{name} band {slot} lost the release at {rate}, peak {peak}"
                        );
                    }
                    // Observe the complete converter response. At 192 kHz
                    // the first 32 frames alone would miss the whole tail.
                    let mut left = vec![0.; 2 * latency + 32];
                    let mut right = left.clone();
                    render(1., &mut left, &mut right);
                    for lane in [left, right] {
                        assert!(lane.iter().all(|x| x.is_finite()));
                        let peak = lane.into_iter().map(f64::abs).fold(0., f64::max);
                        assert!(
                            peak < 1e-5,
                            "{name} band {slot} at {rate} replayed {peak} after {gap} ticks"
                        );
                    }
                }
            }
            params[slot] = 0.5;
        }
    }
}

#[test]
fn an_even_number_of_muted_frames_preserves_odd_even_phase() {
    // The odd cell decays before the even cell. On a fresh attack
    // the second output reveals which cell was selected after standby.
    for (name, slot, second) in [
        ("Air2", 0, -1.61659163),
        ("Air2", 2, -1.61659163),
        ("Energy2", 0, -0.748046875),
    ] {
        let mut params: Vec<_> = find(name).params.iter().map(|p| p.default).collect();
        for process in [Vst3::process, Vst3::process_f32] {
            let mut p = load_small(find(name));
            params[slot] = 1.;
            process(&mut p, 44_100., &params, &mut [0.5], &mut [0.5]);
            params[slot] = 0.5;
            for _ in 0..2 {
                process(&mut p, 44_100., &params, &mut [0.; 1024], &mut [0.; 1024]);
            }
            params[slot] = 1.;
            // Allow the control ramp to complete before a new attack.
            process(&mut p, 44_100., &params, &mut [0.; 128], &mut [0.; 128]);
            let mut left = [0.5, 0.];
            let mut right = left;
            process(&mut p, 44_100., &params, &mut left, &mut right);
            for sample in [left[1], right[1]] {
                assert!(
                    (sample - second).abs() < 1e-5,
                    "{name} band {slot} resumed at {sample}"
                );
            }
        }
    }
}

#[test]
fn alternating_air_banks_do_not_hold_a_sample_across_hiss_edits() {
    let flat = [0.5, 0.5, 0.5, 0., 1.];
    let air = [0.5, 0.5, 1., 0., 1.];
    let both = [1., 0.5, 1., 0., 1.];
    let hiss = [1., 0.5, 0.5, 0., 1.];
    let mut p = load_small(find("Air2"));
    for process in [Vst3::process, Vst3::process_f32] {
        for split in [false, true] {
            // Exercise both parities at the original hold boundary.
            for gap in [2046, 2047] {
                p.reset();
                process(&mut p, 44100., &air, &mut [0.5], &mut [0.5]);
                for count in [1024, gap - 1024] {
                    process(
                        &mut p,
                        44100.,
                        &flat,
                        &mut [0.; 1024][..count],
                        &mut [0.; 1024][..count],
                    );
                }
                let mut left = [0.; 2];
                let mut right = left;
                let size = if split { 1 } else { 2 };
                for (l, r) in left.chunks_mut(size).zip(right.chunks_mut(size)) {
                    process(&mut p, 44100., &both, l, r);
                }
                for sample in left.into_iter().chain(right) {
                    assert!(
                        sample.abs() < 1e-5,
                        "split {split} gap {gap} sample {sample}"
                    );
                }
            }
            // Switch from two banks back to one after a long mute.
            p.reset();
            let mut left = [0.5, 0.];
            let mut right = left;
            let size = if split { 1 } else { 2 };
            for (l, r) in left.chunks_mut(size).zip(right.chunks_mut(size)) {
                process(&mut p, 44100., &both, l, r);
            }
            process(&mut p, 44100., &hiss, &mut [0.; 1024], &mut [0.; 1024]);
            process(&mut p, 44100., &hiss, &mut [0.; 1023], &mut [0.; 1023]);
            let mut left = [0.];
            let mut right = left;
            process(&mut p, 44100., &air, &mut left, &mut right);
            assert!(
                left[0].abs() < 1e-5 && right[0].abs() < 1e-5,
                "trailing miss {left:?}"
            );
        }
    }
}
