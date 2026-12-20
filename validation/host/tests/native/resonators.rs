//! Air2 and Energy2 can suspend individual resonators between DSP ticks.
use super::{Vst3, find, load_small};

#[test]
fn resonators_expire_only_after_the_full_idle_interval() {
    // Bypassed bands hold their own accumulators. Energy2 still advances
    // the shared input history while each band is switched out.
    for (name, bands) in [("Air2", 3), ("Energy2", 8)] {
        let desc = find(name);
        let mut params: Vec<_> = desc.params.iter().map(|p| p.default).collect();
        let mut p = load_small(desc);
        for slot in 0..bands {
            for process in [Vst3::process, Vst3::process_f32] {
                for (hz, gap) in [
                    (44_100usize, 2047usize),
                    (44_100, 2048),
                    (96_000, 2047),
                    (96_000, 2048),
                    (132_300, 2048),
                    (192_000, 2048),
                ] {
                    let rate = hz as f64;
                    let latency = desc.latency_at(rate) as usize;
                    // The control at the center of the window applies
                    // to the design tick. Intervening edits must not
                    // keep a dormant band alive.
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
                    if hz == 96000 {
                        let mut tick = last + 1;
                        for i in start..end {
                            let on = i != at(tick);
                            if !on {
                                tick += 1;
                            }
                            render(if on { 1. } else { 0.5 }, &mut [0.], &mut [0.]);
                        }
                    } else {
                        let mut gap_frames = end - start;
                        while gap_frames > 0 {
                            let block = gap_frames.min(1024);
                            render(0.5, &mut [0.; 1024][..block], &mut [0.; 1024][..block]);
                            gap_frames -= block;
                        }
                    }
                    // Observe the complete converter response. At 192 kHz
                    // the first 32 frames alone would miss the whole tail.
                    let mut left = vec![0.; 2 * latency + 32];
                    let mut right = left.clone();
                    render(1., &mut left, &mut right);
                    for lane in [left, right] {
                        assert!(lane.iter().all(|x| x.is_finite()));
                        let peak = lane.into_iter().map(f64::abs).fold(0., f64::max);
                        if gap == 2047 {
                            assert!(
                                peak > 1e-4,
                                "{name} band {slot} lost its tail at {rate}, peak {peak}"
                            );
                        } else {
                            assert!(peak < 1e-5, "{name} band {slot} at {rate} replayed {peak}");
                        }
                    }
                }
            }
            params[slot] = 0.5;
        }
    }
}

#[test]
fn a_dormant_pair_keeps_its_odd_even_phase() {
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
fn alternating_air_banks_age_on_their_own_visits() {
    let flat = [0.5, 0.5, 0.5, 0., 1.];
    let air = [0.5, 0.5, 1., 0., 1.];
    let both = [1., 0.5, 1., 0., 1.];
    let hiss = [1., 0.5, 0.5, 0., 1.];
    let mut p = load_small(find("Air2"));
    for process in [Vst3::process, Vst3::process_f32] {
        for split in [false, true] {
            // Bank 0 waits one extra tick when Hiss first switches on.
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
                for sample in [left[1], right[1]] {
                    if gap == 2046 {
                        assert!(sample.abs() > 1.6, "short gap {sample}");
                    } else {
                        assert!(sample.abs() < 1e-5, "leading miss {sample}");
                    }
                }
            }
            // Bank 1 stays idle on the second tick of the first block.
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
