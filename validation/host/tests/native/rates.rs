//! Compare the same passage in seconds and hertz across sample rates.
use super::{find, load};
use airwindows_host::Vst3;
use std::f64::consts::TAU;

const RATES: [usize; 6] = [44100, 48000, 88200, 96000, 176400, 192000];

fn tones(rate: usize) -> Vec<f64> {
    (0..rate * 3 / 10)
        .map(|i| {
            [50., 230., 1290., 5070., 11030.]
                .iter()
                .enumerate()
                .map(|(n, hz)| 0.07 * (TAU * hz * i as f64 / rate as f64 + n as f64 * 0.917).sin())
                .sum()
        })
        .collect()
}

fn level(signal: &[f64]) -> f64 {
    10. * (signal.iter().map(|x| x * x).sum::<f64>() / signal.len() as f64).log10()
}

#[test]
fn angle_poles_hold_their_passband_and_depth() {
    for (name, gain) in [("AngleFilter", -7.982), ("Cabs2", 0.035)] {
        let d = find(name);
        let mut fx = load(d);
        let mut params: Vec<_> = d.params.iter().map(|p| p.default).collect();
        if name == "Cabs2" {
            params.fill(0.32);
        }
        for rate in RATES {
            let input = tones(rate);
            let start = rate / 5;
            for process in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                let mut left = input.clone();
                let mut right = input.clone();
                for (l, r) in left.chunks_mut(512).zip(right.chunks_mut(512)) {
                    process(&mut fx, rate as f64, &params, l, r);
                }
                for output in [left, right] {
                    let db = level(&output[start..]) - level(&input[start..]);
                    assert!((db - gain).abs() < 0.01, "{name} at {rate} Hz gave {db} dB");
                }
            }
        }
    }
}
