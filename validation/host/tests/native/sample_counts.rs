//! Native clocks in the original processors. Check both host precisions
//! across uneven callbacks so a per-block reset cannot pass by accident.
use super::{find, render_in_blocks};

const RATES: [f64; 6] = [44_100., 48_000., 88_200., 96_000., 176_400., 192_000.];

#[test]
fn bite_uses_nine_adjacent_samples_and_rate_scaled_gain() {
    let d = find("Bite");
    for rate in RATES {
        assert_eq!(d.latency_at(rate), 4);
        for single in [false, true] {
            for amount in [0.25, 0.75] {
                let gain = (f64::from(amount) * 2. - 1.) * 1.3 * rate / 44_100.;
                let mut left = [1e-12; 32];
                left[11] = 0.125;
                let mut right = left.map(|x| -x);
                render_in_blocks(d, &[amount, 1.], single, rate, 7, &mut left, &mut right);
                for (samples, input) in [(left, 0.125_f64), (right, -0.125)] {
                    for (i, actual) in samples.into_iter().enumerate() {
                        // With one nonzero sample, each outer tap contributes
                        // -gain*x²/2. The center receives all four differences.
                        let expected = match i {
                            11 | 13 | 17 | 19 => -8. * (gain * input * input / 2.).sin(),
                            15 => input + 8. * (2. * gain * input * input).sin(),
                            _ => 0.,
                        };
                        assert!((actual - expected).abs() < 2e-7, "{rate} #{i}: {actual}");
                    }
                }
            }
        }
    }
}

#[test]
fn creature_adds_stages_with_the_square_root_of_the_project_rate() {
    let d = find("Creature");
    for (rate, stages) in RATES.into_iter().zip([33, 34, 46, 48, 65, 67]) {
        assert_eq!(d.latency_at(rate), 0);
        for single in [false, true] {
            // At full Drive each fresh stage halves the sine of the
            // preceding output. The parity correction keeps its sign.
            let mut left = [0.25];
            let mut right = [-0.25];
            render_in_blocks(d, &[1.; 3], single, rate, 1, &mut left, &mut right);
            let expected = (0..stages).fold(0.25_f64, |x, _| x.sin() / 2.);
            for sample in [left[0], -right[0]] {
                assert!((sample / expected - 1.).abs() < 2e-7, "{rate}: {sample}");
            }
        }
    }
}

#[test]
fn creature_does_not_amplify_roundoff_from_a_quiet_channel() {
    let d = find("Creature");
    for rate in [96_000., 192_000.] {
        for single in [false, true] {
            for residue in [1e-21, -1e-20, 1e-17, -1e-16] {
                let mut left = vec![residue; 2048];
                let mut right = vec![1e-5; 2048];
                render_in_blocks(d, &[1.; 3], single, rate, 127, &mut left, &mut right);
                // At full drive one pole can double the DC gain. Keep
                // numerical residue within the original 33-stage bound.
                let bound = residue.abs() * 2_f64.powi(33);
                let peak = left.iter().copied().map(f64::abs).fold(0., f64::max);
                assert!(peak <= bound, "{rate} {residue}: {peak} > {bound}");
                assert!(right[2047] > 0.9, "lost low-level audio at {rate}");
            }
            // A neutral signed mix must leave even these tiny inputs alone.
            let mut left = [1e-21; 16];
            let mut right = [-1e-20; 16];
            render_in_blocks(d, &[1., 1., 0.5], single, rate, 5, &mut left, &mut right);
            assert!(left.iter().all(|x| (x / 1e-21 - 1.).abs() < 2e-7));
            assert!(right.iter().all(|x| (x / -1e-20 - 1.).abs() < 2e-7));
        }
    }
}

#[test]
fn console_zero_smooths_both_sides_of_the_curve_at_the_project_rate() {
    // One isolated pulse makes two equal inputs to the transfer. The
    // second average must give a 1:2:1 triplet over exactly three frames.
    for name in ["Console0Channel", "Console0Buss"] {
        let d = find(name);
        for rate in RATES {
            assert_eq!(d.latency_at(rate), 0);
            for single in [false, true] {
                let mut l = [1e-12; 16];
                l[6] = 0.5;
                let mut r = l.map(|x| -x);
                render_in_blocks(d, &[0.5; 2], single, rate, 7, &mut l, &mut r);
                for signal in [l, r] {
                    let peak = signal[7];
                    assert!(peak.abs() > 0.1);
                    for (i, x) in signal.into_iter().enumerate() {
                        let expected = match i {
                            6 | 8 => peak / 2.,
                            7 => peak,
                            _ => 0.,
                        };
                        assert!((x - expected).abs() < 1e-6, "{name} {rate} frame {i}");
                    }
                }
            }
        }
    }
}

#[test]
fn standalone_slew_monitor_has_only_two_impulse_taps() {
    for rate in RATES {
        for single in [false, true] {
            let mut l = [1e-12; 16];
            l[6] = 0.125;
            let mut r = l.map(|x| -x);
            render_in_blocks(find("SlewOnly"), &[], single, rate, 7, &mut l, &mut r);
            for (i, (x, y)) in l.into_iter().zip(r).enumerate() {
                let expected = match i {
                    6 => 0.125 * std::f64::consts::LN_10,
                    7 => -0.125 * std::f64::consts::LN_10,
                    _ => 0.,
                };
                assert!(
                    (x - expected).abs().max((y + expected).abs()) < 1e-6,
                    "{rate} frame {i}"
                );
            }
        }
    }
}

#[test]
fn same_discrete_input_keeps_the_same_sample_history() {
    // ClipOnly2 and Energy2 changed the clock, unlike their predecessors.
    // Dither randomness is deterministic here. A changed draw separation
    // moves the LSB even at exactly representable input levels.
    for (name, params, delay) in [
        ("ClipOnly", &[][..], 1),
        ("Energy", &[0.5, 0.5, 1., 0.5, 0.5, 0.5, 0.5, 0.5, 1.], 0),
        ("PaulDither", &[0., 0.], 0),
        ("TapeDither", &[0., 0.], 0),
    ] {
        let d = find(name);
        for single in [false, true] {
            let run = |rate| {
                assert_eq!(d.latency_at(rate), delay, "{name}, {rate}");
                let mut l: [f64; 1024] = std::array::from_fn(|i| match name {
                    "ClipOnly" => [0.125, 1.25, 1.5, 0.75, -1.125][i % 5],
                    "Energy" => [0.125, 0.25, 0.125, -0.125, -0.25, -0.125][i % 6],
                    _ => 0.125,
                });
                let mut r = l.map(|x| -x);
                render_in_blocks(d, params, single, rate, 37, &mut l, &mut r);
                [l, r]
            };
            let expected = run(RATES[0]);
            let peak = expected[0].iter().copied().fold(0., f64::max);
            match name {
                "ClipOnly" => assert!((0.75..1.).contains(&peak)),
                "Energy" => assert!(peak > 0.5),
                _ => assert!(expected[0].contains(&(0.125 - 1. / 32768.))),
            }
            for &rate in &RATES[1..] {
                assert!(run(rate) == expected, "{name}, {rate}, single {single}");
            }
        }
    }
}

#[test]
fn spiral_presence_recovers_after_one_quiet_sample() {
    for rate in RATES {
        for single in [false, true] {
            let mut l = [0.5, 1e-12, 0.5, 0.5];
            let mut r = l.map(|x| -x);
            render_in_blocks(
                find("Spiral2"),
                &[1., 0., 1., 0.25, 1.],
                single,
                rate,
                2,
                &mut l,
                &mut r,
            );
            for (i, expected) in [(2, 0.5), (3, 4f64.sin() / 8.)] {
                assert!(
                    (l[i] - expected).abs().max((r[i] + expected).abs()) < 1e-6,
                    "{rate}"
                );
            }
        }
    }
}

#[test]
fn electro_hat_rectifies_before_the_pattern_clock() {
    let d = find("ElectroHat");
    for single in [false, true] {
        let run = |rate| {
            assert_eq!(d.latency_at(rate), 0);
            let mut l = [0.125; 2048];
            let mut r =
                std::array::from_fn::<_, 2048, _>(|i| if i % 200 < 100 { 0.125 } else { -0.125 });
            render_in_blocks(
                d,
                &[0., 0.5, 1., 0.1, 1.],
                single,
                rate,
                101,
                &mut l,
                &mut r,
            );
            assert!(l.iter().zip(r).all(|(x, y)| (x - y).abs() < 1e-7));
            assert!(l.iter().any(|x| x.abs() > 1e-4));
            l
        };
        let full = run(64_000.);
        let half = run(64_001.);
        assert!(full != half);
        for rate in RATES {
            assert!(
                run(rate) == if rate > 64_000. { half } else { full },
                "{rate}"
            );
        }
    }
}

#[test]
fn pockey2_gets_finer_integer_steps_at_96k() {
    for single in [false, true] {
        for (rate, reduction, period) in [
            (44_100., 0.4, 2),
            (44_100., 0.44, 2),
            (96_000., 0.4, 4),
            (96_000., 0.44, 5),
        ] {
            let mut l = [0.25; 16];
            l[0] = 0.125;
            let mut r = l.map(|x| -x);
            render_in_blocks(
                find("Pockey2"),
                &[reduction, 1., 1.],
                single,
                rate,
                3,
                &mut l,
                &mut r,
            );
            for signal in [l, r] {
                let first = signal.iter().position(|x| x.abs() > 0.15);
                assert_eq!(first, Some(period), "{rate} Hz reduction {reduction}");
            }
        }
    }
}
