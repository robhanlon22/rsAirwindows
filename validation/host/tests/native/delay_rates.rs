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

#[test]
fn neutral_returns_keep_the_native_foreground() {
    for (name, p) in [
        ("Noise", &[0.5, 0.5, 0.5, 1., 0.48, 0.][..]),
        ("Cojones", &[0.5, 0.5, 0.5, 1., 1.]),
        ("Silhouette", &[0.]),
        ("TapeFat", &[0.5, 1.]),
        ("Creature", &[1., 1., 0.5]),
        ("Disintegrate", &[0.7, 0.25, 0.4, 0.6, 0.]),
        ("BrightAmbience", &[0., 0.6, 0.6]),
        ("DeRez5", &[1., 1., 0., 1., 0., 1.]),
        ("GlitchShifter", &[0.5, 0.5, 0.5, 0.5, 0.]),
        ("TripleSpread", &[0.5, 0.5, 0.]),
    ] {
        let d = find(name);
        for single in [false, true] {
            for &rate in &RATES {
                let lag = d.latency_at(rate as f64) as usize;
                let mut a: Vec<_> = (0..1024)
                    .map(|i| if i % 2 == 0 { 0.3 } else { -0.1 })
                    .collect();
                let mut b = a.clone();
                let mut expected = a.clone();
                render_in_blocks(d, p, single, rate as f64, 71, &mut a, &mut b);
                if name == "Noise" {
                    // Distance filters the dry input too. It has Average's
                    // window and must retain its native bandwidth and phase.
                    let mut right = expected.clone();
                    render_in_blocks(
                        find("Average"),
                        &[p[4], 1.],
                        single,
                        rate as f64,
                        137,
                        &mut expected,
                        &mut right,
                    );
                }
                for (x, y) in a[lag..].iter().zip(expected) {
                    assert!((x - y).abs() < 2e-7, "{name} {rate} gave {x} expected {y}");
                }
            }
        }
    }
}

#[test]
fn generator_sequences_meet_at_common_instants() {
    for (name, p) in [
        ("VoiceOfTheStarship", &[0.4, 0.75][..]),
        ("ElectroHat", &[0.25, 0.5, 1., 0.1, 1.]),
    ] {
        let d = find(name);
        for single in [false, true] {
            let run = |rate: usize| {
                let lag = if name == "VoiceOfTheStarship" {
                    // No input or monitor, just the synthesis filter.
                    airwindows_dsp::resample::parallel_latency(rate as f64) as usize / 2
                } else {
                    d.latency_at(rate as f64) as usize
                };
                let mut a = vec![0.125; lag + rate / 3];
                let mut b = a.clone();
                render_in_blocks(d, p, single, rate as f64, 223, &mut a, &mut b);
                a.into_iter()
                    .skip(lag)
                    .step_by(rate / 300)
                    .skip(2)
                    .collect::<Vec<_>>()
            };
            let expected = run(44100);
            assert!(expected.iter().any(|x| x.abs() > 1e-4));
            for &rate in &RATES[1..] {
                for (x, y) in run(rate).into_iter().zip(&expected) {
                    assert!((x - y).abs() < 1e-6, "{name} {rate} gave {x} expected {y}");
                }
            }
        }
    }
}

#[test]
fn bright_ambience_preserves_its_first_seventeen_reflections() {
    let d = find("BrightAmbience");
    for single in [false, true] {
        for &rate in &RATES {
            let lag = d.latency_at(rate as f64) as usize;
            let start = rate / 100;
            let mut a = vec![0.; start * 2 + lag];
            a[start] = 0.25;
            let mut b = a.clone();
            render_in_blocks(d, &[1., 0., 0.], single, rate as f64, 173, &mut a, &mut b);
            let area = a.iter().sum::<f64>();
            assert!(
                (area - 17. * 0.25 / 4.).abs() < 1e-3,
                "{rate} gave area {area}"
            );
            let end = start + lag + (313. * rate as f64 / 96000.).round() as usize;
            let peak = a[end - 4..=end + 4]
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.total_cmp(b.1))
                .unwrap();
            assert!(
                peak.0.abs_diff(4) <= 1 && *peak.1 > 0.014,
                "{rate} gave {peak:?}"
            );
        }
    }
}

#[test]
fn sparse_tap_changes_fade_between_whole_responses() {
    use airwindows_host::Vst3;
    for (name, rate, before, after) in [
        ("TapeFat", 44100., &[1., 0.][..], &[1., 1.][..]),
        (
            "TapeDelay",
            44100.,
            &[0., 1., 0., 0., 1., 0.],
            &[0., 1., 0., 0., 1., 1.],
        ),
        ("BrightAmbience", 96000., &[1., 0., 0.], &[1., 1. / 32., 0.]),
    ] {
        for process in [Vst3::process, Vst3::process_f32] {
            let mut instance = super::load_small(find(name));
            let mut render = |p: &[f32]| {
                let mut a: [f64; 1024] = std::array::from_fn(|i| {
                    if name == "BrightAmbience" {
                        0.0625
                    } else if i % 2 == 0 {
                        0.25
                    } else {
                        -0.25
                    }
                });
                let mut b = a;
                process(&mut instance, rate, p, &mut a, &mut b);
                a.map(f64::abs)
            };
            let start = render(before)[1023];
            let response = render(after);
            let change = response[1023] - start;
            assert!(change > 0.2, "{name} had no tap change");
            let mut previous = start;
            for current in response {
                assert!(
                    current >= previous - 2e-7 && current - previous < change * 500. / rate + 2e-7,
                    "{name} {previous} to {current}"
                );
                previous = current;
            }
        }
    }
}

#[test]
fn aligned_room_returns_preserve_the_full_band_foreground() {
    // At zero mix the signal must bypass both conversion filters. Include
    // a near-Nyquist component and check both output ports independently.
    for name in [
        "MV",
        "MV2",
        "VerbThic",
        "VerbTiny",
        "kAlienSpaceship",
        "kStation",
        "kGuitarHall2",
        "kCathedral4",
        "kCathedral5",
        "kBeyond",
        "kWoodRoom",
        "kCathedral3",
        "kGuitarHall",
        "kPlate140",
        "kPlate240",
        "CreamCoat",
        "kPlateA",
        "kPlateB",
        "kPlateC",
        "kPlateD",
        "kCathedral",
        "kCathedral2",
        "ClearCoat",
        "CloudCoat",
        "Infinity",
        "Infinity2",
        "NonlinearSpace",
        "MatrixVerb",
        "Reverb",
        "Echojam",
        "WoodenBox",
        "WoodenChest",
        "Cans",
        "CansAW",
        "Galactic2",
        "PitchDelay",
        "kCosmos",
        "TakeCare",
    ] {
        let d = find(name);
        let mut p: Vec<_> = d.params.iter().map(|x| x.default).collect();
        *p.last_mut().unwrap() = 0.;
        for rate in [44100., 48000., 192000.] {
            let lag = d.latency_at(rate) as usize;
            for single in [false, true] {
                let mut a: Vec<_> = (0..640)
                    .map(|i| if i % 2 == 1 { 0.25 } else { -0.125 })
                    .collect();
                let mut b: Vec<_> = a.iter().map(|x| x * (-0.5)).collect();
                render_in_blocks(d, &p, single, rate, 113, &mut a, &mut b);
                for (i, (l, r)) in a.into_iter().zip(b).enumerate() {
                    let expected = if i < lag {
                        0.
                    } else if (i - lag) % 2 == 1 {
                        0.25
                    } else {
                        -0.125
                    };
                    assert!(
                        (l - expected).abs().max((r + expected * 0.5).abs()) < 2e-7,
                        "{name} at {rate} frame {i} received {l},{r}"
                    );
                }
            }
        }
    }
}

#[test]
fn aligned_room_gain_follows_host_edits_at_the_reported_delay() {
    // Full predelay holds off the entire wet lobe. Observe the isolated
    // direct ramp through a split in the middle of the conversion window.
    use airwindows_host::Vst3;
    for name in ["kPlateA", "kPlate140", "kGuitarHall"] {
        let d = find(name);
        for rate in RATES {
            let hz = rate as f64;
            let lag = d.latency_at(hz) as usize;
            for render in [Vst3::process, Vst3::process_f32] {
                let mut fx = super::load_small(d);
                let mut a = [0.25; 1024];
                let mut b = a;
                let mut p = [1., 0.5, 1., 1., 0.];
                render(&mut fx, hz, &p, &mut a[..71], &mut b[..71]);
                p[4] = 1.;
                render(&mut fx, hz, &p, &mut a[71..], &mut b[71..]);
                for (i, x) in a[lag..].iter().enumerate() {
                    let elapsed = (i + 1).saturating_sub(71) as f64;
                    let expected = 0.25 * (1. - elapsed / (hz * 0.002).floor()).max(0.);
                    assert!(
                        (x - expected).abs() < 2e-7,
                        "{name} at {rate} frame {i} gave {x}, expected {expected}"
                    );
                }
            }
        }
    }
}

#[test]
fn pitch_taps_and_sine_weighted_filter_shelves_keep_their_upper_band() {
    // Test the resonant filters at the open end of the control, where
    // matching only the center can leave a 4 to 12 dB difference.
    for (name, controls, hz) in [
        ("Dattorro", &[1., 0., 1.][..], 18000.),
        ("Suzan", &[1., 0., 1.], 9870.),
        ("Donut", &[0.5, 0.5, 1., 0.5, 0., 0.5, 1.], 18000.),
        ("ADT", &[0.5, 0.68, 0.68, 0.32, 0.32, 0.5], 15070.),
        ("Vibrato", &[0.5, 0., 0., 0., 1.], 15070.),
        ("StereoChorus", &[0.5, 0.], 15070.),
        ("StereoEnsemble", &[0.68, 0.68], 15070.),
        ("PurestEcho", &[0.25, 0.68, 0.68, 0.68, 0.68], 15070.),
        ("Doublelay", &[0.5, 0.02, 0.02, 0., 1.], 15070.),
        ("StereoDoubler", &[0.5, 1.], 15070.),
        ("PitchNasty", &[0.5, 0.5, 0.5, 0., 1., 1.], 15070.),
        ("TripleSpread", &[0.5, 0., 1.], 15070.),
        ("GlitchShifter", &[0.5, 0.5, 0., 0., 1.], 15070.),
        ("DeRez4", &[1., 1., 0., 1.], 15070.),
        ("DeRez5", &[0.875, 1., 0., 1., 0., 1.], 15070.),
    ] {
        let d = find(name);
        let mut reference = 0.;
        for rate in RATES {
            let length = rate * 3 / 10;
            let mut left: Vec<_> = (0..length)
                .map(|i| 0.05 * (std::f64::consts::TAU * hz * i as f64 / rate as f64).sin())
                .collect();
            let mut right = left.clone();
            render_in_blocks(d, controls, false, rate as f64, 113, &mut left, &mut right);
            let power = left[length - rate / 10..]
                .iter()
                .map(|x| x * x)
                .sum::<f64>()
                / (rate / 10) as f64;
            let level = 10. * power.log10();
            if rate == 44100 {
                reference = level;
            }
            assert!(
                (level - reference).abs() < 0.08,
                "{name} at {rate} Hz, {level} vs {reference}"
            );
        }
    }
}
