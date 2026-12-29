//! Held pointwise transforms and moving controls have different timing contracts.
use super::{find, load_small};
use airwindows_host::Vst3;

const RATES: [f64; 6] = [44100., 48000., 88200., 96000., 176400., 192000.];

#[test]
fn pointwise_gains_and_curves_keep_the_native_sample_grid() {
    for name in [
        "Balanced",
        "BitDualPan",
        "BitShiftGain",
        "BitShiftPan",
        "Console6Buss",
        "Dyno",
        "EdIsDim",
        "EveryTrim",
        "Facet",
        "Flipity",
        "Fracture",
        "HermeTrim",
        "Inflamer",
        "LeftoMono",
        "Longhand",
        "MidSide",
        "MoNoam",
        "Mojo",
        "Pafnuty",
        "Pafnuty2",
        "PurestConsole3Buss",
        "PurestConsole3Channel",
        "PurestConsoleBuss",
        "PurestConsoleChannel",
        "PurestSaturation",
        "PurestWarm",
        "Remap",
        "RightoMono",
        "SingleEndedTriode",
        "Spiral",
        "SquareRoot",
        "TapeHack",
        "Trianglizer",
        "Zoom",
        "uLawDecode",
        "uLawEncode",
    ] {
        let desc = find(name);
        let mut effect = load_small(desc);
        for process in [Vst3::process, Vst3::process_f32] {
            for level in [0.32, 0.68] {
                let settings = vec![level; desc.params.len()];
                let mut run = |rate| {
                    effect.reset();
                    let mut left: [f64; 251] =
                        std::array::from_fn(|i| ((47 * i % 251) as f64 - 125.25) / 96.);
                    let mut right = left.map(|x| 0.375 - x * 0.375);
                    process(&mut effect, rate, &settings, &mut left, &mut right);
                    assert_eq!(effect.latency(), 0, "{name} {rate}");
                    [left, right]
                };
                let expected = run(96_000.);
                for rate in RATES {
                    let output = run(rate);
                    for (ch, (actual, reference)) in output.iter().zip(&expected).enumerate() {
                        for (i, (&sample, &held)) in actual.iter().zip(reference).enumerate() {
                            assert_eq!(sample, held, "{name} {level} {rate} {ch} {i}");
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn gain_pan_and_frequency_edits_are_independent_of_callback_size() {
    for name in [
        "PurestDualPan",
        "Console6Channel",
        "Console9Channel",
        "Console9Buss",
        "Console9ChannelMono",
        "Console9BussMono",
        "RingModulator",
        "RingModulatorMono",
        "Fracture2",
        "DCVoltage",
        "Console4Buss",
        "Console4Channel",
        "PurestGain",
        "PurestFade",
    ] {
        let desc = find(name);
        let mut effect = load_small(desc);
        for process in [Vst3::process, Vst3::process_f32] {
            for rate in RATES {
                let mut run = |chunk| {
                    effect.reset();
                    let mut l = [0.125; 783];
                    let mut r = [-0.25; 783];
                    for (start, end, v) in [
                        (0, 17, 0.32),
                        (17, 39, 0.8),
                        (39, 139, 0.14),
                        (139, 783, 0.65),
                    ] {
                        let mut p = vec![v; desc.params.len()];
                        if name == "Fracture2" {
                            p[1] = 0.125;
                        }
                        for (a, b) in l[start..end]
                            .chunks_mut(chunk)
                            .zip(r[start..end].chunks_mut(chunk))
                        {
                            process(&mut effect, rate, &p, a, b);
                        }
                    }
                    [l, r]
                };
                let held = run(1024);
                for n in [1, 31, 127] {
                    let sliced = run(n);
                    for (a, b) in sliced.iter().flatten().zip(held.iter().flatten()) {
                        assert_eq!(a, b, "{name} {rate} Hz, {n} frames");
                    }
                }
            }
        }
    }
}

#[test]
fn capacitor_mix_chases_in_seconds_while_the_filters_rotate_in_samples() {
    for name in ["Capacitor", "Capacitor2"] {
        let d = find(name);
        let mut fx = load_small(d);
        for rate in RATES {
            for process in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                // Lowpass at zero isolates the dry gain during the edit.
                let mut settings = vec![0.; d.params.len()];
                process(&mut fx, rate, &settings, &mut [0.25], &mut [-0.25]);
                settings[d.params.len() - 1] = 1.;
                let mut l = vec![0.25; rate as usize / 100];
                let mut r = vec![-0.25; l.len()];
                for (a, b) in l.chunks_mut(31).zip(r.chunks_mut(31)) {
                    process(&mut fx, rate, &settings, a, b);
                }
                // After 10 ms Capacitor2 has 441 steps of 150/151 decay.
                // Capacitor first passes the edit through two 1 ms ramps.
                // Their last float step sets the retained chase speed,
                // leaving 0.06715 to 0.06838 across the six host rates.
                let (target, tolerance) = if name == "Capacitor2" {
                    (0.25 * (150. / 151_f64).powi(441), 1e-7)
                } else {
                    (0.06777, 0.00065)
                };
                let end = l.len() - 1;
                for sample in [l[end], -r[end]] {
                    assert!(
                        (sample - target).abs() < tolerance,
                        "{name} {rate}: {sample}"
                    );
                }
            }
        }
    }
}

#[test]
fn nonlinear_loss_is_measured_one_design_period_apart() {
    for (name, frequency, setting, tolerance) in [
        ("PurestWarm3", 15070., 0.68, 0.01),
        ("PurestConsole4", 9870., 0.32, 0.01),
        ("PurestConsole4Mono", 9870., 0.32, 0.01),
        ("Spiral3", 15070., 0.68, 0.22),
        ("TapeHack3", 18000., 0.68, 0.18),
        ("Weave", 15070., 0.68, 0.25),
    ] {
        let d = find(name);
        let p = vec![setting; d.params.len()];
        let mut effect = load_small(d);
        for process in [Vst3::process, Vst3::process_f32] {
            let mut reference = 0.;
            for rate in RATES {
                effect.reset();
                let n = rate as usize / 10;
                let phase = |i: usize| {
                    (std::f64::consts::TAU * frequency * (i % n) as f64 / rate).sin_cos()
                };
                let mut a: Vec<_> = (0..2 * n).map(|i| 0.5 * phase(i).0).collect();
                let mut b: Vec<_> = (0..2 * n).map(|i| 0.41 * phase(i).1).collect();
                for (l, r) in a.chunks_mut(127).zip(b.chunks_mut(127)) {
                    process(&mut effect, rate, &p, l, r);
                }
                let (mut re, mut im) = (0., 0.);
                for (i, x) in a[n..].iter().enumerate() {
                    let (sin, cos) = phase(i);
                    re += x * cos;
                    im += x * sin;
                }
                let level = 20. * (re.hypot(im) / n as f64).log10();
                if rate == 44100. {
                    reference = level;
                }
                assert!(
                    (level - reference).abs() < tolerance,
                    "{name} {rate} {level} vs {reference}"
                );
            }
        }
    }
}
