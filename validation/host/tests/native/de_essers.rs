//! Detector history when a filter or a sibilance window changes.
use super::{Vst3, find, load_small};

#[test]
fn closing_the_de_esser_filter_releases_both_histories() {
    // Prime each alternating lane. Leave Intense down during the gap
    // so that the ratio, input and filter can be checked separately.
    for (name, slot) in [("DeBess", 3), ("DeEss", 2)] {
        let desc = find(name);
        for render in [Vst3::process, Vst3::process_f32] {
            for rate in [44_100., 192_000.] {
                for cutoff in [0., 1e-8] {
                    let probe = |level: f64| {
                        let mut p = load_small(desc);
                        let mut params = vec![0.; desc.params.len()];
                        params[slot] = 1.;
                        // Both interleaved lanes are clocked in design periods.
                        let spacing = (rate / 44100_f64).round() as usize;
                        let frames = 2 * spacing;
                        render(
                            &mut p,
                            rate,
                            &params,
                            &mut [level; 16][..frames],
                            &mut [-level; 16][..frames],
                        );
                        params[slot] = cutoff;
                        for _ in 0..(8. * rate / 44100.).ceil() as usize {
                            render(&mut p, rate, &params, &mut [0.; 1024], &mut [0.; 1024]);
                        }
                        params[0] = 1.;
                        let delay = desc.latency_at(rate) as usize;
                        let mut left = [0.; 256];
                        left[..spacing].fill(0.125);
                        left[spacing..frames].fill(-0.125);
                        let mut right = left.map(|x| -x);
                        render(&mut p, rate, &params, &mut left, &mut right);
                        [left, right].map(|side| [side[delay], side[delay + spacing]])
                    };
                    let fresh = probe(0.);
                    let restored = probe(0.5);
                    for (expected, actual) in fresh
                        .into_iter()
                        .flatten()
                        .zip(restored.into_iter().flatten())
                    {
                        assert!(
                            (actual - expected).abs() < 1e-6,
                            "{name} at {rate} cutoff {cutoff} gave {actual} instead of {expected}"
                        );
                    }
                    assert!(restored[0][0] > 0. && restored[1][0] < 0.);
                    assert!(restored[0][1] < 0. && restored[1][1] > 0.);
                }
            }
        }
    }
}

#[test]
fn narrowing_sharp_discards_the_old_outer_difference() {
    for render in [Vst3::process, Vst3::process_f32] {
        let mut p = load_small(find("DeBess"));
        render(
            &mut p,
            44_100.,
            &[1., 0.5, 0.5, 0., 0.],
            &mut [0.5, -0.5, 0.5],
            &mut [-0.5, 0.5, -0.5],
        );
        let mut left = [0.125; 2];
        let mut right = [-0.125; 2];
        render(
            &mut p,
            44_100.,
            &[1., 0., 0.5, 0., 0.],
            &mut left,
            &mut right,
        );
        // The first transition is real. The second input is flat.
        assert!((left[0] - 0.0625125).abs() < 1e-6 && (right[0] + 0.0625125).abs() < 1e-6);
        assert!((left[1] - 0.125).abs() < 1e-6 && (right[1] + 0.125).abs() < 1e-6);
    }
}

#[test]
fn widening_sharp_uses_only_recent_slopes() {
    for render in [Vst3::process, Vst3::process_f32] {
        let probe = |sharp| {
            let mut p = load_small(find("DeBess"));
            let mut left: [f64; 40] = std::array::from_fn(|i| (i as f64 * 1.91).sin() * 0.7);
            let mut right = left.map(|x| -x);
            render(
                &mut p,
                44_100.,
                &[0., sharp, 0.5, 1., 0.],
                &mut left,
                &mut right,
            );
            for _ in 0..8 {
                render(
                    &mut p,
                    44_100.,
                    &[0., 0., 0.5, 1., 0.],
                    &mut [0.; 1024],
                    &mut [0.; 1024],
                );
            }
            let mut left: [f64; 40] = std::array::from_fn(|i| (i as f64 * 2.15 + 1.).sin() * 0.7);
            let mut right = left.map(|x| -x);
            render(
                &mut p,
                44_100.,
                &[1., 1., 0.5, 0., 0.],
                &mut left,
                &mut right,
            );
            [left, right]
        };
        let narrow = probe(0.);
        assert!(narrow[0][0] > 0.5 && narrow[1][0] < -0.5);
        assert_eq!(probe(1.), narrow);
    }
}
