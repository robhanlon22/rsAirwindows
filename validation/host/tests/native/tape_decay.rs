//! Tape controls must release old audio during pauses and on reactivation.
use super::{find, load, load_small};
use airwindows_catalog::CATALOG;
use airwindows_dsp::Metadata;
use airwindows_host::Vst3;

#[test]
fn tape_hack_opens_the_original_averages_at_the_host_rate_boundaries() {
    let mut fx = load_small(find("TapeHack2"));
    // A first sample of .625 has average .625/2, .625/8 or .625/64
    // at the three rates. Apply the same slew mix on both sides of
    // the polynomial. Input .125 times the selected drive gives .625.
    for (rate, expected) in [
        (44_100., 0.4673405350),
        (48_000., 0.4610280783),
        (88_199., 0.3980539326),
        (88_200., 0.3031546858),
        (96_000., 0.2849937234),
        (176_399., 0.1283867896),
        (176_400., 0.0957216900),
        (192_000., 0.0730437687),
    ] {
        for process in [Vst3::process, Vst3::process_f32] {
            fx.reset();
            let (mut l, mut r) = ([0.125], [-0.125]);
            process(&mut fx, rate, &[0.5, 1., 1.], &mut l, &mut r);
            assert_eq!(fx.latency(), 0);
            assert!((l[0] - expected).abs() < 1e-7, "{rate}: {}", l[0]);
            assert!((r[0] + expected).abs() < 1e-7, "{rate}: {}", r[0]);
        }
    }
}

#[test]
fn the_ninth_tape_deck_looks_ahead_one_host_frame_and_limits_hard_edges() {
    let params = [0.5, 0.5, 0.5, 0., 0.5, 0.5, 0., 0.5, 1.];
    for name in ["ToTape9", "ToTape9Mono"] {
        let mut fx = load_small(find(name));
        for rate in [
            44_100., 48_000., 88_199., 88_200., 96_000., 176_399., 176_400., 192_000.,
        ] {
            for process in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                let (mut l, mut r) = ([0.125], [-0.0625]);
                let mut bypass = airwindows_dsp::bypass::DryDelay::new(find(name).latency_at(rate));
                bypass.advance(&l, &r);
                process(&mut fx, rate, &params, &mut l, &mut r);
                assert_eq!(fx.latency(), 1);
                assert!(l[0].abs().max(r[0].abs()) < 1e-7);
                let mut left: [f64; 513] =
                    std::array::from_fn(|i| if i % 11 < 4 { 1. } else { -1. });
                let mut right = left.map(|x| -x);
                bypass.capture(&left[..1], &right[..1], |_, pair| {
                    assert_eq!(pair, [0.125, -0.0625]);
                });
                process(&mut fx, rate, &params, &mut left, &mut right);
                // Playback emphasis can invert the first transient.
                assert!(
                    left[0].abs() > 0.01 && right[0].abs() > 0.01,
                    "{name} {rate}"
                );
                assert!(left[0] * right[0] < 0., "{name} {rate}");
                for samples in [left, right] {
                    assert!(
                        samples.iter().all(|x| x.abs() <= 0.9400001),
                        "{name} {rate}"
                    );
                    assert!(samples.iter().any(|x| x.abs() > 0.25), "{name} {rate}");
                }
            }
        }
    }
}

fn pause_peak(
    desc: &Metadata,
    (name, active, paused): (&str, f32, f32),
    rate: f64,
    single: bool,
) -> f64 {
    const RESTORE: usize = 2 + 256;
    let mut params: Vec<_> = desc
        .params
        .iter()
        .map(|p| match p.name {
            // Keep the tape motion still and isolate the emphasis path from
            // the separate high-pass stage driven by the head bump.
            "Flutter" | "Flutter Speed" | "Head Bump" => 0.0,
            _ => p.default,
        })
        .collect();
    let index = desc
        .params
        .iter()
        .position(|p| p.name == name)
        .expect("filter control");
    params[index] = active;
    let mut peak = 0.0_f64;
    let mut effect = load(desc);
    let mut left = [0.0; 256];
    let mut right = left;
    // Keep rendering through 65,536 silent frames so the resonant
    // head bump has time to decay even at 192 kHz.
    // Restore the control with silent input to expose frozen state.
    for block in 0..RESTORE + 16 {
        if block < 2 {
            for (i, (l, r)) in left.iter_mut().zip(&mut right).enumerate() {
                *l = 0.5 * (i as f64 * 0.024).sin();
                *r = -0.75 * *l;
            }
        } else {
            params[index] = if block < RESTORE { paused } else { active };
            left.fill(0.0);
            right.fill(0.0);
        }
        if single {
            effect.process_f32(rate, &params, &mut left, &mut right);
        } else {
            effect.process(rate, &params, &mut left, &mut right);
        }
        assert!(
            left.iter().chain(&right).all(|x| x.is_finite()),
            "{} {name} at {paused}, {rate}Hz, single={single}, block={block}",
            desc.name
        );
        if block >= RESTORE - 1 {
            for x in left.iter().chain(&right) {
                peak = peak.max(x.abs());
            }
        }
    }
    peak
}

fn check(names: &[&str], controls: &[(&str, f32, f32)]) {
    for &name in names {
        let desc = CATALOG
            .iter()
            .find(|d| d.name == name)
            .expect("tape processor");
        for &control in controls {
            for rate in [44_100.0, 192_000.0] {
                for single in [false, true] {
                    let peak = pause_peak(desc, control, rate, single);
                    assert!(
                        peak < 1.0e-5,
                        "{name} {control:?} at {rate}Hz, single={single}, peak={peak}"
                    );
                }
            }
        }
    }
}

#[test]
fn encoding_and_decoding_release_the_last_sample_on_silence() {
    check(
        &["Dubly2", "ToTape7", "ToTape7Mono"],
        &[
            ("Encode Frequency", 0.5, 0.0),
            ("Decode Frequency", 0.5, 0.0),
        ],
    );
    check(
        &["Dubly3", "ToTape8", "ToTape8Mono", "ToTape9", "ToTape9Mono"],
        &[("Shape", 0.5, 0.0), ("Shape", 0.5, 1.0)],
    );
}

#[test]
fn maximum_head_bump_releases_the_sub_filter() {
    check(
        &["ToTape7", "ToTape7Mono", "ToTape8", "ToTape8Mono"],
        &[("Head Bump", 0.5, 1.0)],
    );
}

#[test]
fn underbias_cannot_hold_a_dc_offset_in_silence() {
    check(DECKS, &[("Bias", 0.0, 0.0)]);
    check(&["TapeBias"], &[("Bias", 0.0, 0.0)]);
}

const DECKS: &[&str] = &[
    "ToTape7",
    "ToTape7Mono",
    "ToTape8",
    "ToTape8Mono",
    "ToTape9",
    "ToTape9Mono",
];

#[test]
fn retuning_the_head_bump_limits_ringing_on_constant_input() {
    for name in std::iter::once("DubSub2").chain(DECKS.iter().copied()) {
        let desc = find(name);
        let mut effect = load_small(desc);
        let mut controls: Vec<_> = desc
            .params
            .iter()
            .map(|p| match p.name {
                "Head Bump" | "Dry/Wet" => 1.0,
                "Flutter" => 0.0,
                _ => p.default,
            })
            .collect();
        let freq = desc
            .params
            .iter()
            .position(|p| p.name == "Head Bump Frequency")
            .expect("head frequency");
        let input = if name == "DubSub2" { 0.125 } else { 1.0 / 64.0 };
        // The tape path still carries a steady signal. Isolate the retune by
        // comparing with a second run at the original center frequency.
        for rate in [44_100.0, 96_000.0, 192_000.0] {
            for render in [Vst3::process, Vst3::process_f32] {
                let mut response = |target| {
                    effect.reset();
                    let mut left = [0.0; 1024];
                    let mut right = left;
                    for block in 0..=8 {
                        controls[freq] = if block == 8 { target } else { 1.0 };
                        left.fill(input);
                        right.fill(-input);
                        render(&mut effect, rate, &controls, &mut left, &mut right);
                    }
                    [left, right]
                };
                let steady = response(1.0);
                let moved = response(0.0);
                for (before, after) in steady.iter().zip(&moved) {
                    if name != "DubSub2" {
                        assert!(before[0].abs() > 0.01);
                    }
                    for (i, (&a, &b)) in before.iter().zip(after).enumerate() {
                        assert!(
                            (a - b).abs() < 1e-6,
                            "{name} at {rate}, frame {i}, held {a}, moved {b}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn resuming_flutter_after_silence_does_not_replay_old_samples() {
    check(DECKS, &[("Flutter", 1.0, 0.0)]);
}

#[test]
fn neutral_bias_lets_the_slew_history_expire() {
    check(DECKS, &[("Bias", 0.9, 0.5)]);
}

#[test]
fn restoring_head_bump_after_silence_does_not_replay_stale_audio() {
    check(DECKS, &[("Head Bump", 0.8, 0.0)]);
}

#[test]
fn the_static_encoder_and_decoder_track_silence_when_turned_down() {
    check(
        &["ToTape7", "ToTape7Mono"],
        &[("Encode Amount", 1.0, 0.0), ("Decode Amount", 1.0, 0.0)],
    );
}

// Compare hosts that differ by just the final control step. A near-DC
// fade, frozen detector or reordered random draw can diverge hundreds
// of samples after the edit, even when the first frame is identical.
fn tape_endpoint(name: &str, parameter: &str, edge: f32) {
    let d = find(name);
    let id = d
        .params
        .iter()
        .position(|p| p.name == parameter)
        .expect("tape parameter");
    let neighbor = if edge == 0. {
        f32::MIN_POSITIVE
    } else {
        1_f32.next_down()
    };
    for rate in [44100., 48000., 192000.] {
        super::adjacent::neighbor_at(name, id, edge, neighbor, true, rate);
    }
}

#[test]
fn the_last_shape_step_preserves_the_logarithmic_gain() {
    for name in ["Dubly3", "ToTape8", "ToTape8Mono", "ToTape9", "ToTape9Mono"] {
        for edge in [0., 1.] {
            tape_endpoint(name, "Shape", edge);
        }
    }
}

#[test]
fn the_last_head_bump_step_keeps_releasing_the_sub_filter() {
    for name in ["ToTape7", "ToTape7Mono", "ToTape8", "ToTape8Mono"] {
        tape_endpoint(name, "Head Bump", 1.);
    }
}

#[test]
fn inaudible_flutter_does_not_change_the_clipping_thresholds() {
    tape_endpoint("ToTape9", "Flutter", 0.);
}
