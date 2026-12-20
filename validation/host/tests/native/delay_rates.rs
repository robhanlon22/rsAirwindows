//! Wall-clock regression tests for the calibrated timing families.
use super::{find, render_in_blocks};
const RATES: [usize; 6] = [44100, 48000, 88200, 96000, 176400, 192000];

#[test]
fn oscillator_motion_matches_at_common_instants() {
    // These oscillators advance before generating the output. Compare
    // t=1/300 s, 2/300 s, ... including many random-speed wraps.
    for (name, params) in [
        ("AutoPan", &[1., 0.25, 0., 1.][..]),
        ("TremoSquare", &[0.83, 1.]),
        ("RingModulator", &[0.79, 0.35, 0.4, 1.]),
        ("RingModulatorMono", &[0.79, 0.4, 1.]),
        ("SoftClock", &[1., 0.125, 1., 0.4, 0.25, 0.7, 1., 0.81]),
        (
            "SoftClock2",
            &[1., 0.125, 1., 0.4, 0.25, 0.25, 0.7, 1., 0.81],
        ),
        ("SoftClock3", &[1., 0.125, 1., 0.6, 0.7]),
    ] {
        for single in [false, true] {
            let samples = |rate: usize| {
                let mut a = vec![0.25; rate / 2];
                if name == "TremoSquare" {
                    // A gate observes its clock only at a zero crossing.
                    for x in a.iter_mut().step_by(2) {
                        *x = -*x;
                    }
                }
                let mut b = a.clone();
                render_in_blocks(find(name), params, single, rate as f64, 317, &mut a, &mut b);
                let step = rate / 300;
                a.into_iter()
                    .skip(step - 1)
                    .step_by(step)
                    .map(f64::abs)
                    .collect::<Vec<_>>()
            };
            let expected = samples(44100);
            assert!(expected.iter().any(|x| *x > 0.01), "{name} was silent");
            for rate in &RATES[1..] {
                for (i, (x, y)) in samples(*rate).into_iter().zip(&expected).enumerate() {
                    assert!(
                        (x - y).abs() < 1e-6,
                        "{name} {rate} at {i} gave {x}, expected {y}"
                    );
                }
            }
        }
    }
}

#[test]
fn moving_heads_keep_their_random_draws_and_offsets_in_time() {
    use std::f64::consts::TAU;
    for (name, p) in [
        ("Flutter", &[1.][..]),
        ("Flutter2", &[1., 1., 1.]),
        ("GalacticVibe", &[1., 1.]),
    ] {
        let d = find(name);
        for single in [false, true] {
            let run = |rate: usize| {
                let lag = d.latency_at(rate as f64) as usize;
                let mut left = (0..rate / 2 + lag)
                    .map(|i| 0.25 * (TAU * 737. * i as f64 / rate as f64).sin())
                    .collect::<Vec<_>>();
                let mut right = left.clone();
                render_in_blocks(d, p, single, rate as f64, 137, &mut left, &mut right);
                left.into_iter()
                    .zip(right)
                    .skip(lag)
                    .step_by(rate / 300)
                    .skip(2)
                    .collect::<Vec<_>>()
            };
            let original = run(44100);
            for rate in &RATES[1..] {
                for ((a, b), (x, y)) in run(*rate).into_iter().zip(&original) {
                    assert!((a - x).abs().max((b - y).abs()) < 1e-6, "{name} {rate}");
                }
            }
        }
    }
}

#[test]
fn stopping_flutter_leaves_the_full_band_input_unchanged() {
    for name in ["Flutter", "Flutter2"] {
        for rate in RATES {
            let d = find(name);
            let lag = d.latency_at(rate as f64) as usize;
            let mut p = vec![1.; d.params.len()];
            p[0] = 0.;
            let mut l: Vec<_> = (0..1024)
                .map(|i| if i % 2 == 0 { 0.25 } else { -0.25 })
                .collect();
            let mut r = l.clone();
            let dry = l.clone();
            render_in_blocks(d, &p, false, rate as f64, 43, &mut l, &mut r);
            assert_eq!(&l[lag..], &dry[..dry.len() - lag], "{name} {rate}");
            assert_eq!(r, l);
        }
    }
}

#[test]
fn averaging_and_velocity_windows_keep_their_gain_and_phase() {
    for (name, params) in [
        ("Average", &[1., 1.][..]),
        ("AverMatrix", &[0.47, 0.26, 0.08]),
        ("GrooveWear", &[0.37, 0.97]),
        ("CrunchyGrooveWear", &[0.49, 0.87]),
    ] {
        let d = find(name);
        // Include the ten-tap Average notch and an off-grid treble tone.
        for hz in [4410., 5120., 10240., 14700., 15360.] {
            let response = |rate: usize| {
                assert_eq!(d.latency_at(rate as f64), 0);
                let mut l = [1e-20; 512];
                l[0] = 0.5;
                let mut r = l.map(|x| -x);
                render_in_blocks(d, params, false, rate as f64, 37, &mut l, &mut r);
                let mut gain = [0.; 2];
                for (i, (a, b)) in l.into_iter().zip(r).enumerate() {
                    let (s, c) = (std::f64::consts::TAU * hz * i as f64 / rate as f64).sin_cos();
                    gain[0] += (a - b) * c;
                    gain[1] += (a - b) * s;
                }
                gain
            };
            let [x, y] = response(44100);
            if name == "Average" && hz == 4410. {
                assert!(x.hypot(y) < 1e-10);
            }
            for &rate in &RATES[1..] {
                let [a, b] = response(rate);
                let error = (x - a).hypot(y - b);
                let limit = if hz % 5120. == 0. { 1e-10 } else { 0.015 };
                assert!(error < limit, "{name} {rate} {hz}: error {error}");
            }
        }
    }
}
