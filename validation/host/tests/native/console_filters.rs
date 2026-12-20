//! Check control smoothing, cutoff history and compressor timing in both precisions.
use super::{find, load, load_small, sweep_steps::neighbor_response};
use airwindows_dsp::Metadata;
use airwindows_host::Vst3;
use std::f64::consts::TAU;

fn settings(d: &Metadata) -> Vec<f32> {
    // Keep the control smoothing period short enough to tune both
    // endpoints before measuring the response.
    d.params
        .iter()
        .map(|p| if p.name == "Smooth" { 0.0 } else { p.default })
        .collect()
}

fn render(
    effect: &mut Vst3<'_>,
    single: bool,
    rate: f64,
    params: &[f32],
    mut left: [f64; 256],
) -> [[f64; 256]; 2] {
    let mut right = left.map(|x| -0.5 * x);
    if single {
        effect.process_f32(rate, params, &mut left, &mut right);
    } else {
        effect.process(rate, params, &mut left, &mut right);
    }
    [left, right]
}

fn offset_after_move(d: &Metadata, index: usize, highpass: bool, single: bool, tone: bool) -> f64 {
    let mut p = load(d);
    let mut params = settings(d);
    let signal = if tone {
        std::array::from_fn(|i| 0.125 * (TAU * (i % 64) as f64 / 64.).sin())
    } else {
        [0.; 256]
    };
    let mut peak = 0.0f64;
    // At 1% the thirteen-pole low-pass now rings for the same time
    // as at 44.1 kHz. Give it 160 ms, then measure four whole blocks.
    // A one-pole ConsoleX3 legitimately passes some 3 kHz. Compare
    // against the very same tone without the earlier DC input.
    let settle = if highpass { 100 } else { 160 };
    let mut reference = (!highpass && tone).then(|| load(d));
    for block in 0..settle + 4 {
        params[index] = match (highpass, block < 32) {
            (true, true) => 0.8,
            (true, false) => 0.001,
            (false, true) => 0.9,
            (false, false) => 0.01,
        };
        let input = if block < 40 { [0.5; 256] } else { signal };
        let mut frame = render(&mut p, single, 192_000., &params, input);
        if let Some(reference) = reference.as_mut() {
            let baseline = render(
                reference,
                single,
                192_000.,
                &params,
                if block < 40 { [0.; 256] } else { signal },
            );
            for (sample, control) in frame.iter_mut().flatten().zip(baseline.iter().flatten()) {
                if block >= settle {
                    assert!(control.abs() < 0.002, "{} stopped attenuating", d.name);
                }
                *sample -= control;
            }
        }
        if block < settle {
            continue;
        }
        for samples in frame {
            assert!(samples.iter().all(|x| x.is_finite()), "{}", d.name);
            let level = samples.iter().copied().map(f64::abs).fold(0., f64::max);
            if highpass && tone {
                assert!(level > 0.01, "{} suppressed the test tone", d.name);
                let mean = samples.iter().sum::<f64>() / samples.len() as f64;
                peak = peak.max(mean.abs());
            } else {
                peak = peak.max(level);
            }
        }
    }
    peak
}

#[test]
fn console_cuts_and_tape_blend_across_the_entire_bypass_fade() {
    for name in [
        "ConsoleHPre",
        "ConsoleHChannel",
        "ConsoleHBuss",
        "ConsoleX2Pre",
        "ConsoleX2Channel",
        "ConsoleXPre",
        "ConsoleXChannel",
        "ConsoleXBuss",
    ] {
        for (index, p) in find(name).params.iter().enumerate() {
            if matches!(p.name, "Tape Drive" | "Highpass" | "Lowpass") {
                let neighbor = if p.default == 1. {
                    1_f32.next_down()
                } else {
                    f32::MIN_POSITIVE
                };
                neighbor_response(name, index, p.default, neighbor, true);
            }
        }
    }
}

#[test]
fn depth_changes_join_adjacent_angle_responses_even_after_the_fade() {
    for name in ["ConsoleX3", "ConsoleX3Mono"] {
        for index in [17, 19] {
            neighbor_response(name, index, 1., 1_f32.next_down(), true);
        }
    }
    for index in [5, 6] {
        neighbor_response("AngleEQ", index, 0.5, 0.5_f32.next_up(), true);
    }
    for name in [
        "ChimeyGuitar",
        "ChimeyGuitar2",
        "PointyGuitar",
        "PunchyGuitar",
    ] {
        neighbor_response(name, 7, 0.5, 0.5_f32.next_up(), false);
    }
}

#[test]
fn near_closed_filters_release_the_previous_level() {
    let mut failures = vec![];
    for name in [
        "Cabs2",
        "ConsoleHChannel",
        "ConsoleHPre",
        "ConsoleX2Channel",
        "ConsoleX2Pre",
        "ConsoleR",
        "ConsoleRMono",
        "ConsoleX3",
        "ConsoleX3Mono",
        "RetroBass",
    ] {
        let d = find(name);
        let mut checked = 0;
        for (index, control) in d.params.iter().enumerate() {
            let highpass = match control.name {
                "Highpass" | "Frequency" => true,
                "Lowpass" => false,
                _ => continue,
            };
            checked += 1;
            for single in [false, true] {
                for tone in [false, true] {
                    let peak = offset_after_move(d, index, highpass, single, tone);
                    if peak > 2e-4 {
                        failures.push((name, control.name, single, tone, peak));
                    }
                }
            }
        }
        assert_eq!(
            checked,
            if matches!(name, "ConsoleR" | "ConsoleRMono" | "RetroBass") {
                1
            } else {
                2
            },
            "{name}"
        );
    }
    assert!(failures.is_empty(), "held levels {failures:?}");
}

#[test]
fn restoring_console_x3_depth_does_not_replay_stale_audio() {
    for name in ["ConsoleX3", "ConsoleX3Mono"] {
        let d = find(name);
        for q in ["Lowpass Depth", "Highpass Depth"] {
            let index = d
                .params
                .iter()
                .position(|p| p.name == q)
                .expect("filter depth");
            for single in [false, true] {
                for rate in [44_100., 192_000.] {
                    let mut p = load(d);
                    let mut params = settings(d);
                    params[index - 1] = 0.8;
                    for block in 0..112 {
                        params[index] = if (32..96).contains(&block) { 0. } else { 1. };
                        let input = if block < 32 { [0.5; 256] } else { [0.; 256] };
                        let frame = render(&mut p, single, rate, &params, input);
                        if block >= 94 {
                            for sample in frame.into_iter().flatten() {
                                assert!(
                                    sample.abs() < 2e-4,
                                    "{name} {q} {single} {rate} {block} {sample}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

// The first control value may be zero or nonzero. These processors share
// a quadratic control clock, including the wet blend in TapeHack3.
const SMOOTHED: [&str; 11] = [
    "ConsoleR",
    "ConsoleRMono",
    "ConsoleX3",
    "ConsoleX3Mono",
    "PurestConsole4",
    "PurestConsole4Buss",
    "PurestConsole4Channel",
    "PurestConsole4Mono",
    "Spiral3",
    "TapeHack3",
    "Weave",
];

fn fader(d: &Metadata) -> usize {
    d.params
        .iter()
        .position(|p| matches!(p.name, "Fader" | "Output"))
        .expect("fader or output control")
}

#[test]
fn initial_impulse_sample_matches_the_response_after_silence() {
    let mut impulse = [0.; 256];
    impulse[0] = 0.125;
    for name in SMOOTHED {
        let d = find(name);
        let smooth = d
            .params
            .iter()
            .position(|p| p.name == "Smooth")
            .expect("Smooth control");
        for single in [false, true] {
            for rate in [44_100., 48_000., 96_000., 192_000.] {
                let mut params = settings(d);
                params[fader(d)] = 0.75;
                let mut fx = load(d);
                // Compare the same input phase. An impulse exactly at
                // frame zero has no interpolation history on its left.
                // At the design rate this still checks the very first frame.
                let delay = d.latency_at(rate) as usize;
                let lead = delay / 2;
                let prime = |effect: &mut Vst3<'_>, params: &[f32], mut frames: usize| {
                    let process = if single {
                        Vst3::process_f32
                    } else {
                        Vst3::process
                    };
                    while frames > 0 {
                        let n = frames.min(256);
                        process(
                            effect,
                            rate,
                            params,
                            &mut [0.; 256][..n],
                            &mut [0.; 256][..n],
                        );
                        frames -= n;
                    }
                };
                prime(&mut fx, &params, rate as usize / 10 + lead);
                let steady = render(&mut fx, single, rate, &params, impulse);
                for speed in [0.0, 0.5, 1.0] {
                    params[smooth] = speed;
                    fx.reset();
                    prime(&mut fx, &params, lead);
                    let cold = render(&mut fx, single, rate, &params, impulse);
                    for ch in 0..2 {
                        let expected = steady[ch][delay];
                        let result = cold[ch][delay];
                        assert!(
                            expected.abs() > 0.01 && (result - expected).abs() < 1e-5,
                            "{name} ch {ch}, {rate} Hz single={single} smooth={speed}, first {result} vs {expected}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn opening_a_zero_fader_still_follows_the_control_clock() {
    for name in SMOOTHED {
        let d = find(name);
        let mut params = settings(d);
        let mut fx = load(d);
        params[fader(d)] = 0.;
        let muted = render(&mut fx, false, 44_100., &params, [0.125; 256]);
        assert!(muted.iter().flatten().all(|x| x.abs() < 1e-5), "{name}");
        params[fader(d)] = 1.;
        let opening = render(&mut fx, false, 44_100., &params, [0.125; 256]);
        for ch in opening {
            assert!(ch[..32].iter().all(|x| x.abs() < 1e-5), "{name}");
            assert!(ch[255].abs() > 0.01, "{name}");
        }
    }
}

fn x3_compression(d: &Metadata, rate: f64, wet: f32, single: bool, size: usize) -> Vec<f64> {
    let mut effect = load(d);
    let mut params = settings(d);
    params[9] = 0.0; // Fastest attack.
    params[10] = 0.3;
    params[14] = 0.37;
    let mut output = Vec::new();
    for threshold in [0.05, 0.05, 0.8, 0.1] {
        params[8] = threshold;
        params[11] = if threshold > 0.5 {
            0.8 * wet + 0.1
        } else {
            wet
        };
        let mut left: [f64; 2048] = std::array::from_fn(|i| 0.92 * (i as f64 * 0.162).cos());
        let mut right = left.map(|x| -0.5 * x);
        for (l, r) in left.chunks_mut(size).zip(right.chunks_mut(size)) {
            if single {
                effect.process_f32(rate, &params, l, r);
            } else {
                effect.process(rate, &params, l, r);
            }
        }
        output.extend(left);
        output.extend(right);
    }
    output
}

#[test]
fn x3_detector_and_mix_are_independent_of_host_block_size() {
    for name in ["ConsoleX3", "ConsoleX3Mono"] {
        let d = find(name);
        for rate in [44_100., 192_000.] {
            for wet in [0., 1.] {
                for single in [false, true] {
                    let reference = x3_compression(d, rate, wet, single, 2048);
                    for size in [1, 127, 512] {
                        let split = x3_compression(d, rate, wet, single, size);
                        let mismatch = reference
                            .iter()
                            .zip(split)
                            .position(|(&a, b)| !a.is_finite() || a.to_bits() != b.to_bits());
                        assert_eq!(
                            mismatch, None,
                            "{name}, wet={wet}, single={single}, rate={rate}, size={size}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn bypassed_lowpass_is_independent_of_depth() {
    for name in ["ConsoleX3", "ConsoleX3Mono"] {
        let d = find(name);
        let mut p = load_small(d);
        let mut c: Vec<_> = d.params.iter().map(|p| p.default).collect();
        // Use the neutral channel/bus setting. Keep the default smoothing period.
        c[13] = 0.5;
        assert_eq!(c[16], 1.0);
        for rate in [44_100., 192_000.] {
            for process in [Vst3::process_f32, Vst3::process] {
                let mut run = |depth| {
                    p.reset();
                    c[17] = depth; // LowpasQ
                    let mut l: [f64; 1024] =
                        std::array::from_fn(|i| if i % 7 == 0 { 0.625 } else { -0.375 });
                    let mut r = l.map(|sample| sample * (-0.25));
                    process(&mut p, rate, &c, &mut l, &mut r);
                    [l, r]
                };
                let shallow = run(0.0);
                let deep = run(1.0);
                for (a, b) in shallow
                    .into_iter()
                    .flatten()
                    .zip(deep.into_iter().flatten())
                {
                    assert_eq!(a, b, "{name} at {rate} Hz, low-pass off");
                }
            }
        }
    }
}

#[test]
fn brief_returns_to_full_depth_allow_the_silent_channel_to_decay() {
    check_skipped_poles("AngleFilter", 3, &mut [0.5, 0.5, 1., 1.]);
    for name in ["ConsoleX3", "ConsoleX3Mono"] {
        let mut controls: Vec<_> = find(name).params.iter().map(|p| p.default).collect();
        controls[13] = 0.5; // Neutral channel/bus mode
        controls[16] = 0.125;
        check_skipped_poles(name, 17, &mut controls);
        controls[16] = 1.0;
        controls[17] = 0.;
        controls[18] = 0.5;
        check_skipped_poles(name, 19, &mut controls);
    }
}

fn check_skipped_poles(name: &str, index: usize, controls: &mut [f32]) {
    let mut p = load_small(find(name));
    for render in [Vst3::process, Vst3::process_f32] {
        p.reset();
        let mut block = |depth, signal, n: usize| {
            controls[index] = depth;
            let mut left = [signal; 1024];
            let mut right = [0.125; 1024];
            render(&mut p, 44_100., controls, &mut left[..n], &mut right[..n]);
            assert!(
                left[..n].iter().all(|s| s.is_finite()),
                "{name} control {index}"
            );
            left[..n].iter().map(|x| x.abs()).fold(0.0, f64::max)
        };
        block(1.0, 0.125, 1024);
        // Reopen the full cascade just often enough to restart its
        // idle timer. The other channel never falls silent.
        let mut last = 0.0;
        for _ in 0..64 {
            block(0.0, 0.0, 1024);
            last = block(1.0, 0.0, 1);
        }
        let peak = last.max(block(1.0, 0.0, 1024));
        assert!(peak < 1e-6, "{name} control {index} replayed {peak}");
        assert!(
            // At 96 kHz the original 28-pole pass at 0.125 needs
            // more than 23 ms to settle. Check both onset and sustain.
            block(1.0, 0.125, 1024).max(block(1.0, 0.125, 1024)) > 0.05,
            "{name} control {index} failed to pass the 0.125 input"
        );
    }
}
