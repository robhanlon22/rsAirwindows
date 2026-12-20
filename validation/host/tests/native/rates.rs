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

#[test]
fn speaker_tail_rings_then_decays_in_the_same_time() {
    let mut fx = load(find("Cabs2"));
    for rate in RATES {
        for process in [Vst3::process, Vst3::process_f32] {
            fx.reset();
            let mut previous = 0;
            let mut peak = 0f64;
            for (ms, setting, level) in [
                (40, 0.9, 0.5),
                (54, 0.01, 0.5),
                (135, 0.01, 0.),
                (140, 0.01, 0.),
                (205, 0.01, 0.),
                (210, 0.01, 0.),
            ] {
                let end = rate * ms / 1000;
                let mut left = vec![level; end - previous];
                let mut right = left.clone();
                for (l, r) in left.chunks_mut(256).zip(right.chunks_mut(256)) {
                    process(&mut fx, rate as f64, &[setting, 0.], l, r);
                }
                if ms == 140 || ms == 210 {
                    peak = left.into_iter().map(f64::abs).fold(0., f64::max);
                    if ms == 140 {
                        assert!(
                            (0.099..0.104).contains(&peak),
                            "{rate} Hz shortened the tail to {peak}"
                        );
                    }
                }
                previous = end;
            }
            assert!(peak < 0.00003, "{rate} Hz held {peak}");
        }
    }
}

#[test]
fn capacitor_banks_keep_their_230_hz_response() {
    for (name, low) in [
        ("Capacitor", 0),
        ("Capacitor2", 0),
        ("CStrip2", 5),
        ("VoiceTrick", 0),
    ] {
        let d = find(name);
        let mut params: Vec<_> = d.params.iter().map(|p| p.default).collect();
        params[low] = 0.32;
        if name != "VoiceTrick" {
            params[low + 1] = 0.32;
        }
        let mut fx = load(d);
        for process in [Vst3::process, Vst3::process_f32] {
            let mut reference = None;
            for rate in RATES {
                fx.reset();
                let mut left: Vec<_> = (0..rate / 5)
                    .map(|i| 0.0625 * (TAU * 230. * i as f64 / rate as f64).sin())
                    .collect();
                let mut right = left.clone();
                for (l, r) in left.chunks_mut(513).zip(right.chunks_mut(513)) {
                    process(&mut fx, rate as f64, &params, l, r);
                }
                let db = level(&left[rate / 10..]);
                let expected = *reference.get_or_insert(db);
                assert!(
                    (db - expected).abs() < 0.01 && db > -65.,
                    "{name} at {rate} Hz gave {db} dB vs {expected}"
                );
            }
        }
    }
}

#[test]
fn oxide_records_both_phases_at_the_old_clock_boundaries() {
    let d = find("IronOxideClassic2");
    let mut fx = load(d);
    let params: Vec<_> = d.params.iter().map(|p| p.default).collect();
    for process in [Vst3::process, Vst3::process_f32] {
        for boundary in [88200., 132300., 176400.] {
            let mut reference = None;
            for rate in [boundary - 1., boundary] {
                for offset in 0..4 {
                    fx.reset();
                    let mut l = [0.; 512];
                    l[offset] = 0.125;
                    let mut r = l.map(|x| -x);
                    process(&mut fx, rate, &params, &mut l, &mut r);
                    let response = &l[offset..offset + 480];
                    let peak = response.iter().copied().map(f64::abs).fold(0., f64::max);
                    let base = reference.get_or_insert_with(|| response.to_vec());
                    let delta = response
                        .iter()
                        .zip(base.iter())
                        .map(|(x, y)| (x - y).abs())
                        .fold(0., f64::max);
                    assert!(
                        peak > 0.01 && delta < 0.00001,
                        "{rate} Hz at {offset}, peak {peak}, difference {delta}"
                    );
                }
            }
        }
    }
}

#[test]
fn allpass_echoes_keep_their_spacing_and_accept_every_input_phase() {
    for name in ["MV", "MV2"] {
        let mut fx = load(find(name));
        for rate in RATES.into_iter().chain([88199, 132299, 132300, 176399]) {
            for process in [Vst3::process, Vst3::process_f32] {
                for phase in 0..rate.div_ceil(44100) {
                    fx.reset();
                    let mut left = vec![0.; rate / 8];
                    let mut right = left.clone();
                    left[phase] = 0.5;
                    for (l, r) in left.chunks_mut(512).zip(right.chunks_mut(512)) {
                        process(&mut fx, rate as f64, &[0.04, 1., 0., 1., 1.], l, r);
                    }
                    assert!(right.iter().all(|x| x.abs() < 1e-7));
                    for echo in [1, 2] {
                        let center = phase + (2088 * echo * rate) / 44100;
                        let radius = rate / 50;
                        let (i, x) = left[center - radius..center + radius]
                            .iter()
                            .enumerate()
                            .max_by(|(_, a), (_, b)| a.abs().total_cmp(&b.abs()))
                            .unwrap();
                        assert!(
                            x.abs() > 0.01 && i.abs_diff(radius) <= 3 * rate.div_ceil(44100),
                            "{name} at {rate}, phase {phase}, echo {echo} at {} with {x}",
                            center - radius + i
                        );
                    }
                }
            }
        }
    }
}
