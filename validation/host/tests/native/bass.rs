//! Bass and subharmonic resonators must decay after the input stops.
use super::{find, load};
use airwindows_dsp::Metadata;
use std::f64::consts::TAU;

fn check_release(d: &Metadata, initial_controls: &[f32], released: &[f32], limit: f64) {
    for single in [false, true] {
        for rate in [44_100., 192_000.] {
            let mut fx = load(d);
            let mut peak = 0f64;
            let mut residual = 0f64;
            // Keep the excitation and the release time fixed in seconds.
            // A fixed block count would let the octave divider
            // decay for only 64 ms at 192 kHz instead of 279 ms.
            let scale = rate / 44100.;
            let blocks = |n: usize| (n as f64 * scale).round() as usize;
            for block in 0..blocks(96) {
                let mut left = [0.; 256];
                let controls = if block < blocks(32) {
                    for (i, x) in left.iter_mut().enumerate() {
                        let t = TAU * (block * 256 + i) as f64 / rate;
                        *x = 0.75 * (73. * t).sin() + 0.15 * (997. * t).cos();
                    }
                    initial_controls
                } else {
                    released
                };
                let mut right = left;
                if single {
                    fx.process_f32(rate, controls, &mut left, &mut right);
                } else {
                    fx.process(rate, controls, &mut left, &mut right);
                }
                for sample in left.into_iter().chain(right) {
                    assert!(sample.is_finite());
                    peak = peak.max(sample.abs());
                    if block >= blocks(80) {
                        residual = residual.max(sample.abs());
                    }
                }
            }
            assert!(
                (0.1..limit).contains(&peak) && residual < 1e-6,
                "{} single={single}, {rate} Hz, peak={peak}, residual={residual}",
                d.name
            );
        }
    }
}

#[test]
fn dub_gate_releases_the_filter_and_both_resonators() {
    let controls = [1., 0.5, 1., 1., 0., 1., 1., 0., 1., 1.];
    for d in [find("DubSub"), find("DubCenter")] {
        check_release(d, &controls, &controls, 12.);
    }
}

#[test]
fn bass_kit_decays_when_sub_gain_rises_after_input_stops() {
    let controls = [1., 0., 1., 1.];
    for initial_controls in [controls, [0.5; 4]] {
        check_release(find("BassKit"), &initial_controls, &controls, 16.);
    }
}

#[test]
fn fathom_five_oscillation_decays_after_input_stops() {
    for frequency in [0., 0.5, 1.] {
        let controls = [1., 1., frequency, 1.];
        check_release(find("FathomFive"), &controls, &controls, 4.);
    }
}

#[test]
fn fathom_five_preserves_opposite_polarities_at_low_levels() {
    let mut fx = load(find("FathomFive"));
    let mut left =
        std::array::from_fn::<_, 1024, _>(|i| 0.0001 * (TAU * 75. * i as f64 / 48_000.).sin());
    let mut right = left.map(|x| -x);
    fx.process(48_000., &[1., 0., 0.5, 1.], &mut left, &mut right);
    let peak = left.iter().map(|x| x.abs()).fold(0f64, f64::max);
    assert!(peak > 1e-6 && peak < 1e-4, "peak={peak}");
    assert!(
        left.into_iter()
            .zip(right)
            .all(|(l, r)| (l + r).abs() < 1e-7)
    );
}

#[test]
fn closing_fathom_five_inputs_clears_the_accumulator_and_output_filters() {
    let mut fx = load(find("FathomFive"));
    let mut left = [0.5; 256];
    let mut right = left;
    fx.process(44_100., &[1.; 4], &mut left, &mut right);
    for _ in 0..16 {
        left.fill(0.);
        right.fill(0.);
        fx.process(44_100., &[0., 0., 1., 1.], &mut left, &mut right);
    }
    assert!(left.into_iter().chain(right).all(|x| x == 0.));
}

#[test]
fn a_hard_stop_cannot_add_an_octave_divider_crossing() {
    let mut fx = load(find("FathomFive"));
    for rate in [44100, 48000, 88200, 96000, 176400, 192000] {
        for render in [
            airwindows_host::Vst3::process,
            airwindows_host::Vst3::process_f32,
        ] {
            fx.reset();
            let end = rate / 5;
            let mut left: Vec<_> = (0..rate / 2)
                .map(|i| {
                    let t = TAU * i as f64 / rate as f64;
                    if i < end {
                        0.75 * (73. * t).sin() + 0.15 * (997. * t).cos()
                    } else {
                        0.
                    }
                })
                .collect();
            let mut right = left.clone();
            for (l, r) in left.chunks_mut(257).zip(right.chunks_mut(257)) {
                render(&mut fx, rate as f64, &[1., 1., 0., 1.], l, r);
            }
            let start = end + fx.latency() as usize;
            for (ms, target, tolerance) in [
                (0, 0.3877, 0.005),
                (64, 0.1194, 0.003),
                (120, 0.000022, 0.000011),
                (180, 0., 1e-6),
            ] {
                let from = start + rate * ms / 1000;
                let peak = left[from..from + rate / 100]
                    .iter()
                    .copied()
                    .map(f64::abs)
                    .fold(0., f64::max);
                assert!(
                    (peak - target).abs() < tolerance,
                    "{rate} Hz, {ms} ms, {peak}"
                );
            }
        }
    }
}
