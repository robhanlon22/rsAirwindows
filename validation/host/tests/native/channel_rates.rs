//! Physical response and automation of channel processors.
use super::{
    find, load, load_small,
    rates::{check_response, rate_controls},
    render_in_blocks,
};
use airwindows_host::Vst3;
use std::f64::consts::TAU;

const RATES: [usize; 6] = [44_100, 48_000, 88_200, 96_000, 176_400, 192_000];

#[test]
fn channel_processors_keep_their_design_tone_balance() {
    // Five-tone chord, 0.68 on continuous controls, 100% wet. X2Buss
    // targets its 96 kHz console path, the others the 44.1 kHz response.
    for (name, target, tolerance) in [
        ("Air", -2.714, 0.005),
        ("Energy", 0.563, 0.005),
        ("Air3", 7.049, 0.008),
        ("Air4", 7.041, 0.015),
        ("Stonefire", 7.861, 0.008),
        ("StoneFireComp", 7.459, 0.005),
        ("Distance", 3.682, 0.005),
        ("Distance2", -3.504, 0.005),
        ("Distance3", -3.011, 0.005),
        ("AtmosphereBuss", -3.327, 0.005),
        ("AtmosphereChannel", -3.372, 0.005),
        ("Channel4", 1.809, 0.005),
        ("Channel5", -1.540, 0.005),
        ("Channel6", -2.550, 0.005),
        ("Channel7", -0.840, 0.005),
        ("Channel8", -0.837, 0.005),
        ("Channel9", -0.837, 0.005),
        ("ChannelX", -0.831, 0.005),
        ("X2Buss", 4.292, 0.005),
        ("Madoggy", 13.562, 0.12),
        ("SideDull", -0.775, 0.03),
        ("Sidepass", -1.649, 0.03),
        ("StereoFX", 1.588, 0.02),
        ("GuitarConditioner", -1.979, 0.17),
        ("DubPlate", -1.292, 0.02),
        ("DubPlate2", 5.423, 0.005),
        ("FromTape", 3.779, 0.005),
    ] {
        check_response(name, &rate_controls(name), target, tolerance);
    }
}

#[test]
fn gain_chase_follows_elapsed_time() {
    for name in ["AtmosphereBuss", "AtmosphereChannel"] {
        let mut fx = load_small(find(name));
        for render in [Vst3::process, Vst3::process_f32] {
            let mut reference = [0.; 3];
            for rate in RATES {
                fx.reset();
                for (j, gain) in [0.1, 0.9, 0.2, 0.8].into_iter().enumerate() {
                    let mut l = vec![0.125; rate / 100];
                    let mut r = vec![-0.125; l.len()];
                    for (a, b) in l.chunks_mut(127).zip(r.chunks_mut(127)) {
                        render(&mut fx, rate as f64, &[gain], a, b);
                    }
                    if j > 0 {
                        let current = l[l.len() - 1];
                        if rate == 44_100 {
                            reference[j - 1] = current;
                        }
                        assert!(
                            (current - reference[j - 1]).abs() < 0.0001,
                            "{name} at {rate}, edit {j}: {current} vs {}",
                            reference[j - 1]
                        );
                    }
                }
            }
        }
    }
}

fn magnitude(samples: &[f64], rate: f64, hz: f64) -> f64 {
    let (mut re, mut im) = (0., 0.);
    for (i, &x) in samples.iter().enumerate() {
        let (s, c) = (TAU * hz * i as f64 / rate).sin_cos();
        re += x * c;
        im += x * s;
    }
    2. * re.hypot(im) / samples.len() as f64
}

#[test]
fn native_slew_limits_preserve_rate_and_avoid_the_design_alias() {
    // The third harmonic of 15.07 kHz folds to 1.11 kHz at 44.1.
    // Total energy includes this alias. Measure the carrier separately.
    for name in ["Slew", "Sinew", "GoldenSlew", "GuitarConditioner"] {
        let desc = find(name);
        let guitar = name == "GuitarConditioner";
        let bound = if guitar {
            0.0081 + 0.0256
        } else {
            (1. - f64::from(0.68_f32)).powi(4)
        };
        for rate in RATES {
            let fs = rate as f64;
            let n = rate / 10;
            let tone: Vec<_> = (0..3 * n)
                .map(|i| 0.025 * (TAU * 15_070. * (i % n) as f64 / fs).sin())
                .collect();
            for single in [false, true] {
                let mut l = tone.clone();
                let mut r = l.clone();
                render_in_blocks(desc, &rate_controls(name), single, fs, 512, &mut l, &mut r);
                let tail = &l[2 * n..];
                let slope = tail
                    .windows(2)
                    .map(|y| (y[1] - y[0]).abs())
                    .fold(0., f64::max)
                    * fs
                    / 44100.;
                assert!(
                    (slope - bound).abs() < 1e-6,
                    "{name} at {rate}, step {slope}"
                );
                let carrier = magnitude(tail, fs, 15_070.);
                let alias = magnitude(tail, fs, 1110.) / carrier;
                let gain = 20. * (carrier / 0.025).log10();
                let target = if guitar { -1.36 } else { -11.48 };
                assert!(
                    (gain - target).abs() < 0.95,
                    "{name} at {rate}, gain {gain} dB"
                );
                if rate == 44_100 {
                    assert!(alias > 0.9, "{name} lost its source-rate foldback");
                }
                if rate >= 88_200 {
                    assert!(alias < 0.01, "{name} at {rate} replayed 1.11 kHz: {alias}");
                }
            }
        }
    }
}

#[test]
fn coarse_edits_stay_smooth_through_reported_latency() {
    // Replay the same triangular sweep twice. Hold one edit in the second
    // rendering to separate its contribution from the incoming waveform.
    const WARM: usize = 2048;
    for (name, id, edit) in [
        ("Compresaturator", 0, 1056),
        ("Distance", 0, 1696),
        ("FromTape", 3, 928),
        ("DubPlate2", 1, 1056),
        ("DubPlate2", 2, 1056),
        ("X2Buss", 2, 1056),
        ("X2Buss", 3, 1056),
        ("X2Buss", 8, 1056),
    ] {
        let desc = find(name);
        let mut fx = load(desc);
        for fs in [48_000., 192_000.] {
            let start = WARM + edit;
            let len = start + desc.latency_at(fs) as usize + 32;
            for process in [Vst3::process, Vst3::process_f32] {
                let [changed, held] = [false, true].map(|skip| {
                    fx.reset();
                    let mut params: Vec<_> = desc.params.iter().map(|p| p.default).collect();
                    let [mut l, mut r] = [(100., 0.), (150., 0.19)].map(|(hz, phase)| {
                        (0..len)
                            .map(|i| 0.25 * (TAU * hz * i as f64 / fs + phase * TAU).sin())
                            .collect::<Vec<_>>()
                    });
                    for i in (0..len).step_by(32) {
                        if i != start || !skip {
                            let position = i.saturating_sub(WARM);
                            params[id] = position.min(2048 - position) as f32 / 1024.;
                        }
                        let end = (i + 32).min(len);
                        process(&mut fx, fs, &params, &mut l[i..end], &mut r[i..end]);
                    }
                    [l, r]
                });
                for (a, b) in changed.iter().zip(held) {
                    let difference = (start..len)
                        .map(|i| ((a[i] - a[i - 1]) - (b[i] - b[i - 1])).abs())
                        .fold(0., f64::max);
                    assert!(
                        difference < 0.02,
                        "{name} control {id} at {fs}, edit step {difference}"
                    );
                }
            }
        }
    }
}
