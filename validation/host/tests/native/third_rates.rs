//! Physical bass tuning, including the generated sub-octave.
use super::{
    find,
    rates::{check_response, rate_controls},
    render_in_blocks,
};
use std::f64::consts::TAU;

#[test]
fn bass_filters_keep_their_design_response() {
    for (name, gain) in [
        ("Floor", 5.0593),
        ("RetroBass", -3.1014),
        ("Deckwrecka", 10.9445),
        ("DubSub2", 3.0508),
        ("SubsOnly", 4.0694),
    ] {
        check_response(name, &rate_controls(name), gain, 0.03);
    }
}

#[test]
fn monitoring_modes_keep_the_same_subwoofer_cutoff() {
    // A small cutoff error is magnified by 26 successive low-pass sections.
    for (name, mode) in [
        ("Ditherbox", 23),
        ("Monitoring", 4),
        ("Monitoring2", 4),
        ("Monitoring3", 4),
    ] {
        let preset = find(name).menu_value(0, mode).unwrap() as f32;
        check_response(name, &[preset], 4.0694, 0.012);
    }
}

#[test]
fn a_72_hz_note_excites_the_same_sub_octave_after_latency_compensation() {
    // Coherent projection of the left output at 36 Hz, using the second
    // half second of a sustained note. Store the 44.1 kHz level in dBFS
    // and sine phase in radians. A one-cycle divider slip flips polarity.
    for (name, params, expected, angle) in [
        ("BassAmp", &[0., 0., 0.8, 0.8][..], -6.5072, -0.53493),
        ("BassKit", &[0.8, 0.5, 0.5, 1.0], -5.8499, 0.39574),
        (
            "DubCenter",
            &[0.5, 0.5, 0.6, 0.8, 0.6, 0.5, 0.8, 0.6, 1., 1.],
            2.7707,
            2.83972,
        ),
        (
            "DubSub",
            &[0.5, 0.5, 0.6, 0.8, 0.6, 0.5, 0.8, 0.6, 1., 1.],
            3.4289,
            2.88878,
        ),
        ("FathomFive", &[0., 1., 0.6, 1.], -3.5105, 2.92851),
    ] {
        let d = find(name);
        for rate in [44_100, 48_000, 88_200, 96_000, 176_400, 192_000] {
            let hz = rate as f64;
            let delay = d.latency_at(hz) as usize;
            for single in [false, true] {
                let mut left = (0..rate + delay)
                    .map(|i| 0.21 * (TAU * 72. * i as f64 / hz + 0.25).sin())
                    .collect::<Vec<_>>();
                let mut right = left.iter().map(|x| x * 0.63).collect::<Vec<_>>();
                render_in_blocks(d, params, single, hz, 257, &mut left, &mut right);
                let (mut sine, mut cosine) = (0., 0.);
                for (i, &x) in left[delay + rate / 2..].iter().enumerate() {
                    let (s, c) = (TAU * 36. * i as f64 / hz).sin_cos();
                    sine += s * x;
                    cosine += c * x;
                }
                let level = 20. * (4. * sine.hypot(cosine) / hz).log10();
                let phase = cosine.atan2(sine);
                assert!(
                    (level - expected).abs() < 0.015 && (phase - angle).abs() < 0.003,
                    "{name} at {rate} Hz gave {level} dBFS and {phase} radians"
                );
            }
        }
    }
}

#[test]
fn bright_signals_reach_the_same_detector_and_output_level() {
    // Unequal quadrature inputs keep Overheads' two serial gain
    // updates distinguishable. Pressure5's calibrated loop should
    // leave the audible passband intact below the clipping threshold.
    for (name, hz, expected, limit) in [
        ("Overheads", 9870., -23.9444, 0.04),
        ("Pressure5", 15070., 14.3615, 0.10),
    ] {
        let controls = rate_controls(name);
        for rate in [44_100, 48_000, 88_200, 96_000, 176_400, 192_000] {
            let n = rate / 10;
            for single in [false, true] {
                let (mut left, mut right): (Vec<_>, Vec<_>) = (0..3 * n)
                    .map(|i| {
                        let (s, c) = (TAU * hz * i as f64 / rate as f64).sin_cos();
                        (0.025 * s, 0.013 * c)
                    })
                    .unzip();
                render_in_blocks(
                    find(name),
                    &controls,
                    single,
                    rate as f64,
                    173,
                    &mut left,
                    &mut right,
                );
                let power = left[2 * n..].iter().map(|x| x * x).sum::<f64>();
                let gain = 10. * (2. * power / (0.025 * 0.025 * n as f64)).log10();
                assert!(
                    (gain - expected).abs() < limit,
                    "{name} at {rate} Hz gave {gain} dB"
                );
            }
        }
    }
}

#[test]
fn a_soft_onset_after_silence_keeps_the_sub_octave_polarity() {
    // A single false crossing can flip the 85 Hz component without
    // changing its level. Project an integer 17 periods and compare
    // against the design-rate sine phase, including the leading gap.
    let split = [0.57, 0.87, 0.75, 0.24, 0.91, 0.43, 0.57, 0.87, 0.75, 1.];
    for (name, params, start, expected) in [
        ("BassAmp", &split[..4], 0., -0.91734),
        ("BassKit", &split[..4], 5.9, -2.08932),
        ("DubCenter", &split[..], 5.9, 3.03837),
        ("DubSub", &split[..], -0.001, 2.92848),
        ("FathomFive", &[0.57, 0.87, 0.75, 1.], 0., -2.49633),
    ] {
        let d = find(name);
        for rate in [44_100, 48_000, 88_200, 96_000, 176_400, 192_000] {
            let hz = rate as f64;
            let delay = d.latency_at(hz) as usize;
            for single in [false, true] {
                let (mut left, mut right): (Vec<_>, Vec<_>) = (0..2 * (rate / 5) + delay)
                    .map(|i| {
                        let t = i.saturating_sub(rate / 100) as f64 / hz;
                        let fade = 0.5 - 0.5 * (TAU * (500. * t).min(0.5)).cos();
                        let (s, c) = (TAU * 170. * t + start).sin_cos();
                        (0.5 * fade * s, 0.41 * fade * c)
                    })
                    .unzip();
                render_in_blocks(d, params, single, hz, 127, &mut left, &mut right);
                let (mut sine, mut cosine) = (0., 0.);
                for (i, &x) in left[delay + rate / 5..].iter().enumerate() {
                    let (s, c) = (TAU * 85. * i as f64 / hz).sin_cos();
                    sine += x * s;
                    cosine += x * c;
                }
                let phase = cosine.atan2(sine);
                assert!(
                    sine.hypot(cosine) > 0.002 * hz && (phase - expected).abs() < 0.003,
                    "{name} {hz} Hz single={single} phase {phase}"
                );
            }
        }
    }
}
