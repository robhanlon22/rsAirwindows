//! Wall-clock regression tests for the calibrated timing families.
use super::{find, render_in_blocks, window};
const RATES: [usize; 6] = [44100, 48000, 88200, 96000, 176400, 192000];

#[test]
fn sparse_transients_follow_the_quantizer_during_resolution_edits() {
    use airwindows_host::Vst3;
    for name in ["DeRez", "DeRez2"] {
        let d = find(name);
        let mut fx = super::load(d);
        for rate in [48000, 88199, 88201, 96000, 192000] {
            for render in [Vst3::process, Vst3::process_f32] {
                let mut run = |top: f32| {
                    fx.reset();
                    let n = rate / 20;
                    let mut left = vec![0.; 3 * n];
                    let mut right = left.clone();
                    for i in (0..left.len()).step_by(131) {
                        left[i] = 0.42;
                        right[i] = -0.42;
                    }
                    for (i, (a, b)) in left.chunks_mut(32).zip(right.chunks_mut(32)).enumerate() {
                        // Start unquantized. Alternate full and low resolution,
                        // then let the quantizer return to full resolution.
                        let low = (n..2 * n).contains(&(i * 32)) && i % 2 == 0;
                        let p = [1., if low { 0.32 } else { top }, 0.32, 1.];
                        render(&mut fx, rate as f64, &p[..d.params.len()], a, b);
                    }
                    left
                };
                let full = run(1.);
                assert!(full.iter().any(|x| x.abs() > 0.1));
                for (a, b) in full.iter().zip(run(1_f32.next_down())) {
                    assert!((a - b).abs() < 1e-6, "{name} at {rate} Hz: {a} vs {b}");
                }
            }
        }
    }
}

#[test]
fn the_converter_cannot_extend_a_quantized_pulse_by_a_capture() {
    use std::f64::consts::{PI, TAU};
    for name in ["DeRez", "DeRez2"] {
        let d = find(name);
        let controls = &[0.32, 0.32, 0.32, 1.][..d.params.len()];
        for single in [false, true] {
            let energy = |rate: usize| {
                let hz = rate as f64;
                let lag = d.latency_at(hz) as usize;
                let mut left = vec![0.; rate * 11 / 100 + lag];
                // Identical band-limited pulse with exact silence
                // outside the five-millisecond raised-cosine taper.
                for (i, x) in left.iter_mut().enumerate() {
                    let time = (i as f64 - 0.1 * hz) / hz;
                    if time.abs() < 0.0025 {
                        let phase = TAU * 16500. * time;
                        let sinc = if phase == 0. { 1. } else { phase.sin() / phase };
                        *x = 0.21 * (1. + (PI * time / 0.0025).cos()) * sinc;
                    }
                }
                let mut right = vec![0.; left.len()];
                render_in_blocks(d, controls, single, hz, 137, &mut left, &mut right);
                assert!(right.iter().all(|x| x.abs() < 1e-6));
                left[lag..].iter().map(|x| x * x).sum::<f64>() / hz
            };
            let reference = energy(44100);
            assert!(reference > 1e-8);
            for rate in RATES
                .into_iter()
                .skip(1)
                .chain([44101, 88199, 88201, 176399, 176401])
            {
                let difference = 10. * (energy(rate) / reference).log10();
                assert!(
                    difference.abs() < 0.03,
                    "{name} at {rate} Hz: {difference} dB"
                );
            }
        }
    }
}

#[test]
fn oscillator_motion_matches_at_common_instants() {
    // Host input begins at t=0. An oscillator advancing before output
    // must keep that design-phase offset at every host rate. Compare
    // t=0, 1/300 s, 2/300 s, ... including many random-speed wraps.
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
                    for x in a.iter_mut().skip(1).step_by(2) {
                        *x = -*x;
                    }
                }
                let mut b = a.clone();
                render_in_blocks(find(name), params, single, rate as f64, 317, &mut a, &mut b);
                let step = rate / 300;
                a.into_iter()
                    .step_by(step)
                    .map(|x| if name == "TremoSquare" { x.abs() } else { x })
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
fn oscillator_phase_and_wet_edits_keep_their_gain_continuous() {
    use airwindows_host::Vst3;
    for rate in RATES {
        let mut pan = super::load(find("AutoPan"));
        let mut gate = super::load(find("TremoSquare"));
        for render in [Vst3::process, Vst3::process_f32] {
            pan.reset();
            gate.reset();
            let frames = rate / 400;
            let mut run = |phase| {
                let mut right = vec![0.25; frames];
                render(
                    &mut pan,
                    rate as f64,
                    &[0., phase, 0., 1.],
                    &mut vec![0.25; frames],
                    &mut right,
                );
                right
            };
            let start = run(0.)[0];
            // Both endpoints describe the same channel phase.
            assert!(run(1.).iter().all(|x| (x - start).abs() < 1e-6));
            let change = run(0.25);
            assert!(change[frames - 1] - start > 0.1);
            let mut last = start;
            for x in change {
                assert!((x - last).abs() < 0.25 * 500. / rate as f64);
                last = x;
            }
            // At zero frequency this gate stays closed. A wet edit
            // should only slew the mix, with no new zero crossing.
            render(&mut gate, rate as f64, &[0., 0.], &mut [0.25], &mut [0.25]);
            let mut left = vec![0.25; frames];
            render(
                &mut gate,
                rate as f64,
                &[0., 1.],
                &mut left,
                &mut vec![0.25; frames],
            );
            let mut last = 0.25;
            for x in left {
                assert!((x - last).abs() < 0.55 * 500. / rate as f64);
                last = x;
            }
            assert!(last.abs() < 1e-6);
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
        // Average and AverMatrix move their combs with the sample rate.
        // The two velocity filters retain the original physical frequencies.
        let adjacent = matches!(name, "Average" | "AverMatrix");
        for hz in [4410., 5120., 10240., 14700., 15360., 19620.] {
            let response = |rate: usize| {
                assert_eq!(d.latency_at(rate as f64), 0);
                let mut l = [1e-20; 512];
                l[0] = 0.5;
                let mut r = l.map(|x| -x);
                render_in_blocks(d, params, false, rate as f64, 37, &mut l, &mut r);
                let mut gain = [0.; 2];
                for (i, (a, b)) in l.into_iter().zip(r).enumerate() {
                    let basis = if adjacent { 44100. } else { rate as f64 };
                    let (s, c) = (std::f64::consts::TAU * hz * i as f64 / basis).sin_cos();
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
                let limit = if adjacent || hz == 19620. {
                    1e-10
                } else {
                    0.015
                };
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
        ("TapeDust", &[0., 1.]),
        ("TapeDustFix", &[0., 1.]),
        ("TapeDustFix", &[f32::MIN_POSITIVE, 1.]),
        ("IronOxide5", &[0.5; 7]),
        ("ToTape5", &[0.; 6]),
        ("ToTape6", &[0.; 6]),
        ("Dubly", &[1., 0.]),
        ("Dubly2", &[1., 1., 1., 1., 1., 1., 0.]),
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
                    // Noise keeps its own time-calibrated Distance window.
                    let weights = airwindows_dsp::delay::Weights::audio(
                        rate as f64,
                        44100.,
                        airwindows_dsp::noise::smoothing_weights(f64::from(p[4])),
                    );
                    let mut window = airwindows_dsp::delay::Fir::<64, 1>::default();
                    for x in &mut expected {
                        *x = window.process([*x], &weights)[0];
                    }
                }
                for (x, y) in a[lag..].iter().zip(expected) {
                    assert!((x - y).abs() < 2e-7, "{name} {rate} gave {x} expected {y}");
                }
            }
        }
    }
}

#[test]
fn starship_sequences_meet_at_common_instants() {
    let name = "VoiceOfTheStarship";
    let p = &[0.4, 0.75];
    let d = find(name);
    for single in [false, true] {
        let run = |rate: usize| {
            // No input or monitor, just the synthesis filter.
            let lag = airwindows_dsp::resample::full_window_latency(rate as f64) as usize / 2;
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
            assert_eq!(lag, 0);
            for channel in [a, b] {
                let mut expected = vec![0.; channel.len()];
                for tap in [
                    11, 19, 41, 47, 73, 109, 121, 143, 151, 181, 191, 209, 223, 239, 271, 289, 313,
                ] {
                    expected[start + tap] = 0.25 / 4.;
                }
                for (i, (&got, want)) in channel.iter().zip(expected).enumerate() {
                    assert!((got - want).abs() < 1e-7, "{rate} frame {i} gave {got}");
                }
            }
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

// Integrate the actual host input at design instants, process that
// signal at 44.1 kHz, and reconstruct every expected output frame.
// An off-grid impulse is spread over different neighboring samples at
// each offset. A nonlinear insert can legitimately respond differently.
pub(super) fn check_tape_pulse(name: &str, rate: f64, offset: usize, single: bool, clip: bool) {
    use airwindows_dsp::bypass::DryDelay;
    let d = find(name);
    let p: Vec<_> = d
        .params
        .iter()
        .map(|p| if p.name == "Flutter" { 0. } else { p.default })
        .collect();
    let scale = rate / 44100.;
    let lag = if rate == 44100. {
        0
    } else {
        2 * (24. * scale).ceil() as usize - 1
    };
    let latency = lag + if clip { scale.ceil() as usize } else { 0 };
    // The design rendering already contains one tick of lookahead.
    // Delay reconstruction by the remaining fraction of a host frame.
    let phase = if clip { scale.ceil() - scale } else { 0. };
    assert_eq!(d.latency_at(rate) as usize, latency);
    let mut left = [0.; 512];
    left[offset] = 0.125;
    let mut right = left.map(|x| -x);

    // Include a block ending at the impulse. The dry bypass history
    // must be present even if every earlier callback was fully wet.
    let mut bypass = DryDelay::new(d.latency_at(rate));
    bypass.advance(&left[..=offset], &right[..=offset]);
    for (block, (a, b)) in left[offset + 1..]
        .chunks(32)
        .zip(right[offset + 1..].chunks(32))
        .enumerate()
    {
        bypass.capture(a, b, |i, frame| {
            let pulse = 32 * block + i + 1 == latency;
            assert_eq!(
                frame,
                if pulse { [0.125, -0.125] } else { [0.; 2] },
                "{name} {rate}"
            );
        });
    }

    let mut a: Vec<_> = (0..512)
        .map(|i| window::sample(&left, f64::from(i) * scale, scale))
        .collect();
    let mut b: Vec<_> = a.iter().map(|x| -x).collect();
    render_in_blocks(d, &p, false, 44100., 113, &mut a, &mut b);
    render_in_blocks(d, &p, single, rate, 32, &mut left, &mut right);
    for (actual, design) in [(&left, a), (&right, b)] {
        let peak = actual.iter().copied().map(f64::abs).fold(0., f64::max);
        assert!(peak > 0.01, "{name} {rate} offset {offset} peak {peak}");
        for (i, &x) in actual.iter().enumerate() {
            // Only IronOxide5 has a separate mix fader. There are no
            // mix commands before time zero, including the pre-ring.
            let expected = if name == "IronOxide5" && i < lag {
                0.
            } else {
                window::sample(&design, (i as f64 - lag as f64 - phase) / scale, 1.)
            };
            assert!(
                (expected - x).abs() < 2e-6,
                "{name} {rate} offset {offset} frame {i} expected {expected} got {x}"
            );
        }
    }
}

#[test]
fn tape_clip_lookahead_and_bypass_span_host_blocks() {
    for name in ["ToTape7", "ToTape7Mono", "ToTape8", "ToTape8Mono"] {
        for rate in RATES {
            for single in [false, true] {
                check_tape_pulse(name, rate as f64, 31, single, true);
            }
        }
    }
}

#[test]
fn reopening_after_a_zero_control_keeps_the_tape_and_delay_state() {
    use airwindows_host::Vst3;
    use std::f64::consts::TAU;

    // Record with muted headroom or undetectably small flutter, then
    // reopen. The silent interval must not discontinuously change history.
    for (name, settings, slot, warm) in [
        ("ADT", &[1., 0.5, 1., 0.5, 0.5, 0.5][..], 0, 0.005),
        ("ToTape5", &[0.25, 0., 0., 0.7, 1., 1.], 3, 0.105),
    ] {
        let mut fx = super::load_small(find(name));
        for rate in RATES {
            let hz = rate as f64;
            let start = (warm * hz) as usize;
            let n = start + rate / 20;
            for process in [Vst3::process, Vst3::process_f32] {
                let mut render = |value| {
                    fx.reset();
                    let mut left = vec![0.; n];
                    if name == "ADT" {
                        left[0] = 1e-4;
                    } else {
                        for (i, x) in left.iter_mut().enumerate() {
                            *x = 0.3 * (TAU * i as f64 * 4920. / hz).cos();
                        }
                    }
                    let mut right: Vec<_> = left.iter().map(|x| -x).collect();
                    let mut p = settings.to_vec();
                    p[slot] = value;
                    for (part, controls) in [(0..start, &p[..]), (start..n, settings)] {
                        for (a, b) in left[part.clone()]
                            .chunks_mut(113)
                            .zip(right[part].chunks_mut(113))
                        {
                            process(&mut fx, hz, controls, a, b);
                        }
                    }
                    left.extend(right);
                    left
                };
                let base = render(0.);
                assert!(base[start..n].iter().any(|x| x.abs() > 0.1));
                let delta = base
                    .iter()
                    .zip(render(f32::MIN_POSITIVE))
                    .map(|(a, b)| (a - b).abs())
                    .fold(0., f64::max);
                assert!(delta < 1e-6, "{name} reopened {delta} apart at {rate}");
            }
        }
    }
}

#[test]
fn opposite_bends_cannot_select_an_old_lap_from_a_rounding_residue() {
    use airwindows_host::Vst3;
    use std::f64::consts::TAU;

    for (name, params) in [
        ("StereoDoubler", &[0., 1.][..]),
        ("Doublelay", &[0., 0., 0., 0., 1.]),
    ] {
        let mut fx = super::load_small(find(name));
        for rate in RATES {
            for process in [Vst3::process, Vst3::process_f32] {
                let hz = rate as f64;
                let n = 1024 + rate / 8;
                let mut render = |reverse| {
                    fx.reset();
                    let mut p = params.to_vec();
                    let mut left: Vec<_> = (0..n)
                        .map(|i| {
                            let t = TAU * i as f64 / hz;
                            0.3 * (375. * t).cos() + 0.4 * (4920. * t).sin()
                        })
                        .collect();
                    let mut right: Vec<_> = left.iter().map(|x| -x).collect();
                    for (span, detune) in [(0..512, 0.), (512..1024, reverse), (1024..n, 0.5)] {
                        p[0] = detune;
                        for (a, b) in left[span.clone()]
                            .chunks_mut(137)
                            .zip(right[span].chunks_mut(137))
                        {
                            process(&mut fx, hz, &p, a, b);
                        }
                    }
                    left.extend(right);
                    left
                };
                let base = render(1.);
                assert!(base[1024..n].iter().any(|x| x.abs() > 0.3));
                let delta = base
                    .iter()
                    .zip(render(1_f32.next_down()))
                    .map(|(a, b)| (a - b).abs())
                    .fold(0., f64::max);
                assert!(delta < 0.0001, "{name} at {rate} changed {delta}");
            }
        }
    }
}

#[test]
fn tape_delay_retires_decayed_feedback_without_disabling_regeneration() {
    use airwindows_host::Vst3;

    let mut fx = super::load_small(find("TapeDelay"));
    for rate in RATES {
        for process in [Vst3::process, Vst3::process_f32] {
            fx.reset();
            // At zero delay and neutral tone, 0.1 * 0.975^2500 is below
            // the input guard. Raising the loop gain must not resurrect it.
            let warm = rate * 6 / 100;
            let n = warm + rate / 40;
            let mut left = vec![0.; n];
            left[0] = 0.1;
            let mut right = left.clone();
            right[warm] = 1e-21;
            for (span, feedback) in [(0..warm, 0.75), (warm..n, 1.)] {
                let p = [0., 1., 0., feedback, 0.5, 1.];
                for (a, b) in left[span.clone()]
                    .chunks_mut(241)
                    .zip(right[span].chunks_mut(241))
                {
                    process(&mut fx, rate as f64, &p, a, b);
                }
            }
            assert!(left[..warm].iter().any(|x| x.abs() > 0.01));
            assert!(
                left[warm..].iter().all(|x| x.abs() < 1e-7),
                "{rate} revived a retired tail"
            );
            assert!(
                right[warm..].iter().any(|x| x.abs() >= 3.9),
                "{rate} discarded a live input"
            );
            assert!(right.iter().all(|x| x.abs() < 5.));
        }
    }
}

#[test]
fn tape_dust_keeps_each_draw_and_sign_without_delaying_the_original() {
    for name in ["TapeDust", "TapeDustFix"] {
        let d = find(name);
        for single in [false, true] {
            let mut design = Vec::new();
            for rate in RATES {
                let serial = d.latency_at(rate as f64) as usize;
                let lag = if name == "TapeDust" {
                    assert_eq!(serial, 0);
                    if rate == 44100 {
                        0
                    } else {
                        (24 * rate).div_ceil(44100)
                    }
                } else {
                    serial
                };
                let step = rate / 300;
                let mut left = vec![0.125; step * 16 + lag];
                let mut right = vec![-0.25; left.len()];
                render_in_blocks(
                    d,
                    &[1., 1.],
                    single,
                    rate as f64,
                    137,
                    &mut left,
                    &mut right,
                );
                if name == "TapeDust" && rate != 44100 {
                    assert!((left[0] - 0.125).abs() < 1e-7);
                }
                let draws: Vec<_> = (1..16)
                    .map(|i| [left[lag + i * step], right[lag + i * step]])
                    .collect();
                if rate == 44100 {
                    assert!((draws[0][0] - draws[1][0]).abs() > 1e-4);
                    design = draws;
                } else {
                    for (frame, (now, expected)) in draws.iter().zip(&design).enumerate() {
                        for ch in 0..2 {
                            assert!(
                                (now[ch] - expected[ch]).abs() < 2e-7,
                                "{name} {rate} {frame} {ch} got {} expected {}",
                                now[ch],
                                expected[ch]
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn tape_motion_and_driven_heads_keep_their_spectrum() {
    // Checking only a quiet signal hides the nonlinearity of the
    // moving heads. Retuning the detector alone missed up to 11.8 dB.
    for (name, controls, hz, amplitude, limit) in [
        ("Discontinuity", &[0.95][..], 18000., 0.5, 0.09),
        ("Discontapeity", &[1.], 18000., 0.5, 0.03),
        ("Tape", &[0.57, 0.87], 170., 0.025, 0.01),
        ("TapeBias", &[0.32], 1390., 0.025, 0.01),
        ("ChromeOxide", &[0.68; 2], 15070., 0.025, 0.08),
        ("Dubly", &[0.68, 1.], 15070., 0.025, 0.01),
        (
            "Dubly2",
            &[0.68, 0.68, 0.68, 0.68, 0.68, 0.68, 1.],
            15070.,
            0.025,
            0.01,
        ),
        ("Dubly3", &[0.57, 0.87, 0.75, 0.24], 15070., 0.025, 0.02),
        ("ToTape7", &[0.32; 10], 1390., 0.025, 0.05),
        ("ToTape7Mono", &[0.32; 10], 1390., 0.025, 0.05),
        ("ToTape8", &[0.32; 9], 1390., 0.025, 0.05),
        ("ToTape8Mono", &[0.32; 9], 1390., 0.025, 0.05),
    ] {
        let mut reference = 0.;
        for rate in RATES {
            let level = tape_level(name, controls, hz, amplitude, rate);
            if rate == 44100 {
                reference = level;
            }
            assert!(
                (level - reference).abs() < limit,
                "{name} at {rate} Hz gave {level} vs {reference}"
            );
        }
    }
}

#[test]
fn native_tape_motion_and_emphasis_follow_the_host_rate() {
    // With Flutter, Bias and Head Bump engaged the native pre-emphasis
    // and averaging stages change the level. Mono applies drive twice.
    for (name, levels) in [
        (
            "ToTape9",
            [-53.871, -52.928, -49.136, -48.853, -47.635, -47.540],
        ),
        (
            "ToTape9Mono",
            [-61.606, -60.657, -56.842, -56.556, -55.322, -55.226],
        ),
    ] {
        for (rate, expected) in RATES.into_iter().zip(levels) {
            let level = tape_level(name, &[0.32; 9], 1390., 0.025, rate);
            assert!((level - expected).abs() < 0.05, "{name} {rate} {level} dB");
        }
    }
}

fn tape_level(name: &str, controls: &[f32], hz: f64, amplitude: f64, rate: usize) -> f64 {
    let n = rate / 10;
    let mut left: Vec<_> = (0..3 * n)
        .map(|i| amplitude * (std::f64::consts::TAU * hz * i as f64 / rate as f64).sin())
        .collect();
    let mut right = left.clone();
    render_in_blocks(
        find(name),
        controls,
        false,
        rate as f64,
        239,
        &mut left,
        &mut right,
    );
    10. * (left[2 * n..].iter().map(|x| x * x).sum::<f64>() / n as f64).log10()
}

#[test]
fn tape_head_bump_and_speed_edits_start_on_the_active_waveform() {
    // At the bottom of its range, 1/1000 of the physical speed span
    // already changes the pole by ten percent. Move the speed control
    // before evaluating its taper. A live resonance also needs a fade.
    for (name, slot, start, stop) in [
        ("IronOxideClassic", 1, 0., 1.),
        ("IronOxideClassic2", 1, 0.25, 0.85),
        ("IronOxide5", 1, 0., 1.),
        ("IronOxide5", 2, 0., 1.),
        ("ToTape7", 6, 1., 0.),
        ("ToTape7Mono", 6, 1., 0.),
        ("ToTape8", 6, 1., 0.),
        ("ToTape8Mono", 6, 1., 0.),
        ("ToTape9", 6, 1., 0.),
        ("ToTape9Mono", 6, 1., 0.),
    ] {
        let d = find(name);
        let render = |target| {
            let mut fx = super::load_small(d);
            let mut p: Vec<_> = d
                .params
                .iter()
                .map(|x| if x.name == "Flutter" { 0. } else { x.default })
                .collect();
            p[slot] = start;
            let mut left: Vec<_> = (0..4461)
                .map(|i| {
                    let phase = f64::from(i) * std::f64::consts::TAU / 44100.;
                    0.18 * (phase * 92.).sin() + 0.025 * (phase * 440.).cos()
                })
                .collect();
            let mut right = left.clone();
            for (a, b) in left[..4458]
                .chunks_mut(257)
                .zip(right[..4458].chunks_mut(257))
            {
                fx.process(44100., &p, a, b);
            }
            p[slot] = target;
            fx.process(44100., &p, &mut left[4458..], &mut right[4458..]);
            left
        };
        let steady = render(start);
        let moved = render(stop);
        for (x, y) in steady[4458..].iter().zip(&moved[4458..]) {
            assert!((x - y).abs() < 0.005, "{name} {slot} moved {x} to {y}");
        }
    }
}

#[test]
fn native_delay_heads_hold_upper_treble_level_and_phase() {
    use std::f64::consts::TAU;
    // Carrier phase reveals tap drift even in a cancellation notch.
    // Align the dry path first, then measure the last 100 ms after
    // the longest recorded voice has arrived on both channels.
    let cases = [
        ("ADT", &[0.5, 0.68, 0.68, 0.32, 0.32, 0.5][..]),
        ("Vibrato", &[0.5, 0., 0., 0., 1.]),
        ("Golem", &[0.5, 0.9, 0.45]),
        ("Hombre", &[0.68, 0.68]),
        ("StereoEnsemble", &[0.68, 0.68]),
        ("PurestEcho", &[0.25, 0.68, 0.68, 0.68, 0.68]),
        ("Doublelay", &[0.5, 0.02, 0.02, 0., 1.]),
        ("StereoDoubler", &[0.5, 1.]),
        ("PitchNasty", &[0.5, 0.5, 0.5, 0., 1., 1.]),
        ("SampleUndelay", &[0.57, 0.87, 0.75, 0.24]),
        ("Flutter", &[0.68]),
        ("Flutter2", &[0.68, 0.68, 1.]),
        ("GalacticVibe", &[0.68, 0.68]),
    ];

    for (name, p) in cases {
        let d = find(name);
        let emphasis = matches!(name, "Vibrato" | "StereoDoubler" | "Doublelay");
        for hz in [18470., 19650.] {
            let mut reference = (0., 0.);
            for rate in RATES {
                let n = rate / 10;
                let lag = d.latency_at(rate as f64) as usize;
                let omega = TAU * hz / rate as f64;
                let mut l = (0..3 * n + lag)
                    .map(|i| 0.025 * (omega * i as f64).sin())
                    .collect::<Vec<_>>();
                let mut r = l.clone();
                render_in_blocks(d, p, false, rate as f64, 113, &mut l, &mut r);
                let (mut power, mut sine, mut cosine) = (0., 0., 0.);
                for (i, &x) in l[2 * n + lag..].iter().enumerate() {
                    let (a, b) = (omega * i as f64).sin_cos();
                    power += x * x;
                    sine += x * a;
                    cosine += x * b;
                }
                let level = 10. * (power / n as f64).log10();
                let phase = cosine.atan2(sine);
                if rate == 44100 {
                    reference = (level, phase);
                }
                let db = (level - reference.0).abs();
                let radians = (phase - reference.1 + std::f64::consts::PI).rem_euclid(TAU)
                    - std::f64::consts::PI;
                let (gain_limit, phase_limit) = if emphasis { (0.28, 0.09) } else { (0.03, 0.03) };
                assert!(
                    db < gain_limit && radians.abs() < phase_limit,
                    "{name}, {rate} Hz at {hz} Hz, deviation {db} dB, {radians} rad"
                );
            }
        }
    }
}

fn check_silent_input(name: &str, params: &[f32], rate: f64, blocks: usize) {
    use airwindows_dsp::noise::DENORMAL_THRESHOLD;
    use airwindows_host::Vst3;

    let mut fx = super::load_small(find(name));
    for process in [Vst3::process, Vst3::process_f32] {
        fx.reset();
        for i in 0..blocks {
            let mut left = [0.; 1024];
            let mut right = left;
            process(&mut fx, rate, params, &mut left, &mut right);
            // A silent insert must not excite the next insert in a chain,
            // even at the input threshold for denormal protection.
            for x in left.into_iter().chain(right) {
                assert!(
                    x.abs() < DENORMAL_THRESHOLD,
                    "{name} {rate} Hz block {i}: {x}"
                );
            }
        }
    }
}

#[test]
fn clipping_and_preemphasis_do_not_promote_the_silence_guard() {
    for (name, controls) in [
        ("ADClip7", &[1., 0., 1., 0.][..]),
        ("ADClip8", &[1.; 3]),
        ("Fracture2", &[1.; 5]),
        ("Dattorro", &[1., 0., 1.]),
        ("Suzan", &[1., 0., 1.]),
        ("Donut", &[0.5, 0.5, 1., 0.5, 0., 0.5, 1.]),
        ("Dubly", &[1., 1.]),
        ("Dubly2", &[1., 0., 1., 1., 0., 0., 1.]),
        ("Dubly3", &[1.; 4]),
        ("IronOxide5", &[1.; 7]),
        ("IronOxideClassic", &[1., 0., 1.]),
        ("IronOxideClassic2", &[1., 0., 1.]),
        ("Tape", &[1., 1.]),
        ("FromTape", &[1., 0., 1., 1., 1.]),
        ("ToTape6", &[1., 0., 1., 0., 1., 1.]),
    ] {
        for rate in [44100., 192000.] {
            check_silent_input(name, controls, rate, 16);
        }
    }
    for name in [
        "ToTape7",
        "ToTape7Mono",
        "ToTape8",
        "ToTape8Mono",
        "ToTape9",
        "ToTape9Mono",
    ] {
        // Neutral and minimum bias exercise different hold paths.
        for bias in [0., 0.5] {
            let controls = [1., 0., 1., 0., 1., bias, 1., 0., 1., 0.];
            for rate in [44100., 192000.] {
                check_silent_input(name, &controls[..find(name).params.len()], rate, 16);
            }
        }
    }
}

#[test]
fn intentional_room_tone_keeps_its_level_across_host_rates() {
    // Wet RMS from 1 to 2 s of silence at maximum regeneration. Allow
    // the repaired right delay to redistribute the original reflections.
    for (name, target) in [
        ("kCyberCity", -82.2),
        ("kRockstar", -76.2),
        ("kRockstar2", -60.2),
    ] {
        let desc = find(name);
        let mut controls: Vec<_> = desc.params.iter().map(|p| p.default).collect();
        controls[0] = 1.;
        *controls.last_mut().expect("room mix") = 1.;
        for single in [false, true] {
            let mut reference = None;
            for rate in [44100, 48000, 96000, 192000] {
                let mut left = vec![0.; 2 * rate];
                let mut right = left.clone();
                render_in_blocks(
                    desc,
                    &controls,
                    single,
                    rate as f64,
                    1024,
                    &mut left,
                    &mut right,
                );
                assert!(
                    left.iter().chain(&right).all(|x| x.abs() < 0.01),
                    "{name} at {rate} Hz"
                );
                let energy: f64 = left[rate..]
                    .iter()
                    .chain(&right[rate..])
                    .map(|x| x * x)
                    .sum();
                let db = 10. * (energy / (2 * rate) as f64).log10();
                assert!((db - target).abs() < 1., "{name} at {rate} Hz: {db} dB");
                let first = *reference.get_or_insert(db);
                assert!(
                    (db - first).abs() < 0.05,
                    "{name} at {rate} Hz: {db} vs {first}"
                );
            }
        }
    }
}

#[test]
fn long_feedback_does_not_build_room_tone_from_silence() {
    for name in [
        "VerbSixes",
        "VerbSevens",
        "VerbThic",
        "VerbTiny",
        "ClearCoat",
        "CloudCoat",
        "kAlienSpaceship",
        "kBeyond",
        "kCathedral4",
        "kCathedral5",
        "kGuitarHall2",
        "kStation",
        "kCosmos",
        "kWoodRoom",
        "Ultralight",
        "Ultralight2",
        "Ultralight3",
        "Infinity",
        "Infinity2",
    ] {
        let params: Vec<_> = find(name)
            .params
            .iter()
            .map(|p| match p.name {
                "Regen" | "Feedback" | "Decay" | "Sustain" | "Length" | "Wet" | "Liveness" => 1.,
                _ => p.default,
            })
            .collect();
        check_silent_input(name, &params, 44100., 48);
    }
}

#[test]
fn high_gain_stages_leave_a_silent_input_below_the_next_guard() {
    // Full boosts and alternating endpoints also exercise bipolar offsets.
    for name in [
        "Air",
        "Air3",
        "Air4",
        "AngleEQ",
        "Apicolypse",
        "Balanced",
        "BassDrive",
        "Baxandall",
        "Baxandall2",
        "Baxandall3",
        "BezEQ3",
        "BezEQ4",
        "Biquad2",
        "BiquadDouble",
        "BiquadTriple",
        "BlockParty",
        "BussColors4",
        "CStrip",
        "CStrip2",
        "Calibre",
        "Cider",
        "ConsoleHBuss",
        "ConsoleHChannel",
        "ConsoleHPre",
        "ConsoleLAChannel",
        "ConsoleMCChannel",
        "ConsoleMDChannel",
        "ConsoleR",
        "ConsoleRMono",
        "ConsoleX2Buss",
        "Crystal",
        "Dirt",
        "Distortion",
        "Drive",
        "DrumSlam",
        "DubCenter",
        "DubPlate2",
        "Dynamics4",
        "Dynamics4Mono",
        "EQ",
        "Elation",
        "EveryTrim",
        "FatEQ",
        "Fracture",
        "HardVacuum",
        "Hypersoft",
        "Logical4",
        "Loud",
        "Luxor",
        "MackEQ",
        "Mackity",
        "NCSeventeen",
        "Neverland",
        "OneCornerClip",
        "OrbitKick",
        "OrbitKickMono",
        "Podcast",
        "PodcastDeluxe",
        "Point",
        "Pop",
        "Pop2",
        "Precious",
        "Pressure4",
        "Pressure4Mono",
        "Pressure5",
        "PurestDualPan",
        "PurestFade",
        "PurestGain",
        "PurestSaturation",
        "PurestSquish",
        "Pyewacket",
        "PyewacketMono",
        "Shape",
        "SmoothEQ",
        "SmoothEQ2",
        "Spiral3",
        "Stonefire",
        "SubTight",
        "TapeHack2",
        "Thunder",
        "Weave",
        "X2Buss",
        "YBandpass",
        "YHighpass",
        "YLowpass",
        "YNotBandpass",
        "YNotHighpass",
        "YNotLowpass",
        "YNotNotch",
        "YNotch",
    ] {
        let d = find(name);
        for mode in 0..3 {
            let mut params: Vec<_> = (0..d.params.len())
                .map(|i| {
                    if mode == 0 {
                        1.
                    } else {
                        ((i + mode) % 2) as f32
                    }
                })
                .collect();
            if matches!(name, "OrbitKick" | "OrbitKickMono") {
                params[4] = 0.;
            }
            for rate in [44_100., 192_000.] {
                check_silent_input(name, &params, rate, 2);
            }
        }
    }
}
