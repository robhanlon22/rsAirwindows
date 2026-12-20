//! Endpoint edits measured against an otherwise untouched, driven signal.
use super::edits::pulse;

#[test]
fn a_one_frame_control_excursion_cannot_switch_the_response_at_once() {
    for (name, index, from, split) in [
        ("Air", 1, 0., false),
        ("Energy", 6, 0., false),
        ("Highpass", 0, 0., false),
        ("Highpass2", 3, 0., true),
        ("Holt", 3, 0., true),
        ("Holt2", 0, 0., false),
        ("Kalman", 1, 0., false),
        ("Lowpass", 0, 0., false),
        ("Lowpass2", 3, 0., true),
        ("MidBump", 3, 1., true),
        ("Preponderant", 3, 0., true),
        ("SideDull", 0, 0., false),
        ("Sidepass", 0, 0., false),
        ("SmoothEQ", 3, 1., true),
        ("SmoothEQ2", 7, 1., true),
        ("Stonefire", 3, 0., true),
        ("Weight", 1, 1., true),
    ] {
        for rate in [44_100., 48_000., 96_000.] {
            let [onset, delayed, peak] = pulse(name, index, rate, from, split);
            assert!(
                onset.max(delayed) < 0.005 && peak < 0.06,
                "{name} at {rate} Hz: {onset}, {delayed}, {peak}"
            );
        }
    }
}

#[test]
fn hot_boosts_retrace_the_first_reversal() {
    for (name, index) in [
        ("DubPlate2", 0),
        ("SmoothEQ", 0),
        ("SmoothEQ2", 2),
        ("Stonefire", 0),
    ] {
        for rate in [44_100., 48_000., 96_000.] {
            for from in [0., 1.] {
                let [_, _, peak] = pulse(name, index, rate, from, true);
                assert!(peak < 0.025, "{name} at {rate} Hz, from {from}: {peak}");
            }
        }
    }
}

#[test]
fn menu_reversals_keep_the_preceding_response_live() {
    for name in [
        "Biquad",
        "BiquadDouble",
        "BiquadTriple",
        "BiquadOneHalf",
        "BiquadStereo",
        "Biquad2",
        "BiquadNonLin",
        "Channel9",
        "HypersonX",
        "UltrasonX",
    ] {
        for rate in [44_100., 48_000., 96_000.] {
            for from in [0., 1.] {
                let [start, delayed, peak] = pulse(name, 0, rate, from, true);
                assert!(
                    start.max(delayed) < 0.01 && peak < 0.02,
                    "{name} at {rate} Hz: {start}, {delayed}, {peak}"
                );
            }
        }
    }
}

#[test]
fn changing_the_response_does_not_excite_a_resonant_cascade() {
    use super::{Vst3, find, load};
    for name in ["BiquadDouble", "BiquadTriple"] {
        let d = find(name);
        let mut p = load(d);
        let mut values: Vec<_> = d.params.iter().map(|v| v.default).collect();
        for render in [Vst3::process, Vst3::process_f32] {
            for rate in [44_100., 48_000., 96_000.] {
                for reverse in [false, true] {
                    p.reset();
                    let mut block = |start: usize, index: usize| {
                        values[0] = d.menu_value(0, index).unwrap() as f32;
                        let (mut l, mut r): (Vec<_>, Vec<_>) = (start..start + 1024)
                            .map(|i| {
                                let w = std::f64::consts::TAU * (i as f64 - 2048.) / rate;
                                (0.25 * (67. * w).sin(), -0.25 * (53. * w).cos())
                            })
                            .unzip();
                        render(&mut p, rate, &values, &mut l, &mut r);
                        l.into_iter().chain(r).map(f64::abs).fold(0_f64, f64::max)
                    };
                    block(0, usize::from(reverse));
                    block(1024, usize::from(reverse));
                    let peak = block(2048, usize::from(!reverse));
                    assert!(peak < 0.3, "{name} at {rate} Hz, reverse={reverse}: {peak}");
                }
            }
        }
    }
}
