//! Closing a filter must not turn its last sample into a permanent tone.
use super::{find, load};
use airwindows_catalog::CATALOG;
use airwindows_host::Vst3;

#[test]
fn closing_a_filter_releases_both_channels_on_silence() {
    // Exercise both interleaved histories with different final values.
    // Check peak, not just the mean: alternating held values can cancel.
    // For cubed cutoffs use 0.001 so that 1 - coefficient still
    // differs from one even at the highest sample rate.
    const TINY: f32 = f32::EPSILON;
    let cases = [
        ("Air4", 2, TINY),
        ("AngleEQ", 3, TINY),
        ("AngleEQ", 6, TINY),
        ("BigAmp", 1, TINY),
        ("ChimeyGuitar", 6, TINY),
        ("ChimeyGuitar", 7, TINY),
        ("ChimeyGuitar2", 6, TINY),
        ("ChimeyGuitar2", 7, TINY),
        ("Dattorro", 0, 0.001),
        ("Density", 1, 0.001),
        ("Density2", 1, 0.001),
        ("Density3", 1, 0.001),
        ("Dirt", 2, 0.001),
        ("Drive", 1, 0.001),
        ("Edge", 2, 0.001),
        ("Elliptical", 0, 0.001),
        ("FireAmp", 0, TINY),
        ("FireAmp", 1, TINY),
        ("Floor", 0, TINY),
        ("Hermepass", 0, 0.001),
        ("Highpass", 0, 0.001),
        ("Highpass2", 0, TINY),
        ("Highpass2", 1, TINY),
        ("Kalman", 0, TINY),
        ("LeadAmp", 0, TINY),
        ("LeadAmp", 1, TINY),
        ("LilAmp", 1, TINY),
        ("Lowpass", 0, TINY),
        ("Lowpass2", 0, TINY),
        ("Lowpass2", 1, TINY),
        ("Mastering2", 0, 0.001),
        ("MidAmp", 1, TINY),
        ("MultiBandDistortion", 0, 0.001),
        ("Noise", 0, TINY),
        ("Noise", 3, TINY),
        ("PointyGuitar", 6, TINY),
        ("PointyGuitar", 7, TINY),
        ("PunchyGuitar", 6, TINY),
        ("PunchyGuitar", 7, TINY),
        ("RetroBass", 0, TINY),
        ("SideDull", 0, 0.001),
        ("Sidepass", 0, 0.001),
        ("Spiral2", 1, 0.001),
        ("StereoFX", 1, 0.001),
        ("Suzan", 0, 0.001),
        ("XLowpass", 0, TINY),
    ];
    for (name, control, low) in cases {
        for target in [0., low] {
            check_tail(name, control, target);
        }
    }
}

fn check_tail(name: &str, control: usize, target: f32) {
    let desc = CATALOG
        .iter()
        .find(|d| d.name == name)
        .expect("catalog entry");
    for single in [false, true] {
        for rate in [44_100.0, 192_000.0] {
            let mut effect = load(desc);
            let mut params: Vec<_> = desc.params.iter().map(|p| p.default).collect();
            if name == "Air4" {
                params[3] = 1.0;
            }
            if matches!(name, "AngleEQ" | "XLowpass")
                || (control == 1 && matches!(name, "Lowpass2" | "Highpass2"))
            {
                params.fill(1.0);
            }
            let mut peak = 0.0_f64;
            for block in 0..66 {
                let mut left = [0.0; 256];
                let mut right = left;
                params[control] = if block < 2 { 1.0 } else { target };
                if block < 2 {
                    for (i, (l, r)) in left.iter_mut().zip(&mut right).enumerate() {
                        *l = 0.5 * (i as f64 * 0.024).sin();
                        *r = -0.75 * *l;
                    }
                }
                if single {
                    effect.process_f32(rate, &params, &mut left, &mut right);
                } else {
                    effect.process(rate, &params, &mut left, &mut right);
                }
                for &x in left.iter().chain(&right) {
                    assert!(x.is_finite(), "{name}");
                    if block >= 64 {
                        peak = peak.max(x.abs());
                    }
                }
            }
            assert!(
                peak < 2e-4,
                "{name} control {control} at {target}, {rate} Hz, single={single}, peak {peak}"
            );
        }
    }
}

#[test]
fn closing_the_filter_under_signal_does_not_leave_a_dc_offset() {
    for (d, controls) in [
        (find("AngleFilter"), &[0][..]),
        (find("Capacitor"), &[0, 1][..]),
        (find("Capacitor2"), &[0, 1][..]),
        (find("VoiceTrick"), &[0][..]),
        (find("CStrip2"), &[5, 6][..]),
    ] {
        for &control in controls {
            for rate in [44_100., 192_000.] {
                for closed in [0., 0.001] {
                    let mut params: Vec<_> = d.params.iter().map(|p| p.default).collect();
                    // Both filters bypass when LowCap is fully open and HiCap is zero.
                    if d.name == "CStrip2" && control == 6 {
                        params[5] = 0.82;
                    }
                    let mut fx = load(d);
                    // A smoothing control can take thousands of samples to
                    // close. Hold the input at 0.125 until it reaches the endpoint.
                    for (level, setting, frames) in [
                        (0.125, 1., 512),
                        (0.125, closed, 8_192),
                        (0., closed, 16_384),
                    ] {
                        // Give the three-way bank the same number of
                        // updates and the chase the same time to close.
                        let frames = (f64::from(frames) * rate / 44100.).ceil() as usize;
                        params[control] = setting;
                        let mut l = vec![level; frames];
                        let mut r = vec![-level * 0.5; frames];
                        for (left, right) in l.chunks_mut(1024).zip(r.chunks_mut(1024)) {
                            fx.process(rate, &params, left, right);
                        }
                        if level == 0.0 {
                            let tail = frames - 512;
                            assert!(
                                l[tail..].iter().chain(&r[tail..]).all(|x| x.abs() < 1e-6),
                                "{} #{control} at {closed}, {rate} Hz",
                                d.name
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn filter_offset_does_not_return_when_input_resumes() {
    let tone =
        std::array::from_fn(|i| 0.25 * (std::f64::consts::TAU * 9.0 * i as f64 / 256.0).sin());
    let mut params = [1.0; 8];
    params[3] = 1.0e-6;
    compare_histories(find("AngleEQ"), 44_100., &params, 3, tone, 255);
    compare_histories(find("Hermepass"), 192_000., &[0.001, 0.5], 0, tone, 255);
}

#[test]
fn changing_noise_bandwidth_does_not_leave_a_dc_step() {
    // Maximum Decay intentionally sustains noise after the input stops. Compare
    // two instances with identical generator draws and surge instead.
    let params = [0.01, 0.5, 0.5, 1., 0., 1.];
    compare_histories(find("Noise"), 44_100., &params, 0, [0.; 256], 512);
}

fn compare_histories(
    desc: &airwindows_dsp::Metadata,
    rate: f64,
    params: &[f32],
    control: usize,
    next: [f64; 256],
    blocks: usize,
) {
    let mut open = params.to_vec();
    open[control] = 1.0;
    let first = std::array::from_fn(|i| 0.5 * (i as f64 * 0.024).sin());
    for single in [false, true] {
        let mut warm = load(desc);
        let mut steady = load(desc);
        let mut difference = 0.0f64;
        for block in 0..blocks + 2 {
            let input = if block < 2 { first } else { next };
            let run = |processor: &mut Vst3<'_>, p: &[f32]| {
                let mut left = input;
                let mut right = input.map(|x| -0.75 * x);
                if single {
                    processor.process_f32(rate, p, &mut left, &mut right);
                } else {
                    processor.process(rate, p, &mut left, &mut right);
                }
                [left, right]
            };
            let a = run(&mut warm, if block < 2 { &open } else { params });
            let b = run(&mut steady, params);
            if block >= blocks + 2 - 16 {
                for (x, y) in a.into_iter().flatten().zip(b.into_iter().flatten()) {
                    assert!(x.is_finite() && y.is_finite());
                    difference = difference.max((x - y).abs());
                }
            }
        }
        assert!(
            difference < 1e-6,
            "{} single={single}, difference {difference}",
            desc.name
        );
    }
}
