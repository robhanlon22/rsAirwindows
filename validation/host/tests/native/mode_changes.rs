//! Mode changes must never reinterpret stored samples or replay inactive monitors.
use super::{find, load_small};
use airwindows_dsp::Metadata;
use airwindows_host::Vst3;

fn select(d: &Metadata, mode: usize) -> [f32; 1] {
    [d.menu_value(0, mode).expect("known menu choice") as f32]
}

fn block<const N: usize>(
    processor: &mut Vst3<'_>,
    rate: f64,
    single: bool,
    mode: &[f32; 1],
    level: f64,
) -> [[f64; N]; 2] {
    let mut left = [level; N];
    let mut right = [-level; N];
    if single {
        processor.process_f32(rate, mode, &mut left, &mut right);
    } else {
        processor.process(rate, mode, &mut left, &mut right);
    }
    [left, right]
}

#[test]
fn studio_tan_keeps_the_pending_frame_when_word_length_changes() {
    let d = find("StudioTan");
    let mut processor = load_small(d);
    for single in [false, true] {
        for from in 0..6 {
            for to in 0..6 {
                processor.reset();
                block::<64>(&mut processor, 48_000., single, &select(d, from), 0.0125);
                let [left, right] =
                    block::<3>(&mut processor, 48_000., single, &select(d, to), -0.004);
                for (i, expected) in [0.0125, 0.0125, -0.004].into_iter().enumerate() {
                    let tolerance = 4. / 32768.;
                    assert!(
                        (left[i] - expected).abs() < tolerance
                            && (right[i] + expected).abs() < tolerance,
                        "mode {from} to {to} at frame {i}: {left:?}, {right:?}"
                    );
                }
            }
        }
    }
    assert_eq!(processor.latency(), 2);
}

#[test]
fn studio_tan_feedback_stays_within_two_quantization_steps() {
    let d = find("StudioTan");
    let mut processor = load_small(d);
    for mode in 0..6 {
        let scale = if mode < 3 { 8388608.0 } else { 32768.0 };
        for frequency in [0., 20., 440., 22_050.] {
            let signal =
                |i: usize| 0.125 * (std::f64::consts::TAU * frequency * i as f64 / 48_000.).cos();
            processor.reset();
            let mut previous = [0.; 2];
            for block in 0..64 {
                let input: [f64; 256] = std::array::from_fn(|i| signal(block * 256 + i));
                let mut left = input;
                let mut right = input.map(|x| -x);
                processor.process(48_000., &select(d, mode), &mut left, &mut right);
                for ((l, r), x) in left.into_iter().zip(right).zip(input) {
                    let error = (l - previous[0]).abs().max((r + previous[0]).abs()) * scale;
                    assert!(
                        error <= 2.000_001,
                        "mode {mode} at {frequency} Hz: {error} steps"
                    );
                    previous = [previous[1], x];
                }
            }
        }
    }
}

#[test]
fn dither_draws_cannot_become_audio_when_switching_monitors() {
    let d = find("Ditherbox");
    let mut processor = load_small(d);
    for single in [false, true] {
        for from in 0..22 {
            for to in [22, 24] {
                processor.reset();
                block::<67>(&mut processor, 44_100., single, &select(d, from), 0.);
                let samples = block::<4>(&mut processor, 44_100., single, &select(d, to), 0.);
                assert!(
                    samples.iter().flatten().all(|x| x.abs() < 2e-7),
                    "mode {from} to {to}: {samples:?}"
                );
            }
        }
    }
}

#[test]
fn slew_monitors_use_the_immediately_preceding_input() {
    for (name, slew) in [
        ("Ditherbox", 22),
        ("Monitoring", 3),
        ("Monitoring2", 3),
        ("Monitoring3", 3),
    ] {
        let d = find(name);
        let mut processor = load_small(d);
        for single in [false, true] {
            processor.reset();
            block::<16>(&mut processor, 48_000., single, &select(d, 0), 0.25);
            let samples = block::<128>(&mut processor, 48000., single, &select(d, slew), 0.25);
            for (ch, signal) in samples.iter().enumerate() {
                for (i, &sample) in signal.iter().enumerate() {
                    let sign = if ch == 0 { 1. } else { -1. };
                    let reference = sign * 0.25 * (1. - (i + 1) as f64 / 96.).max(0.);
                    assert!(
                        (sample - reference).abs() < 1e-6,
                        "{name} {ch} {i} {sample} {reference}"
                    );
                }
            }
        }
    }
}

#[test]
fn reselecting_a_monitoring_mode_does_not_replay_stored_audio() {
    for name in ["Ditherbox", "Monitoring", "Monitoring2", "Monitoring3"] {
        let d = find(name);
        let mut processor = load_small(d);
        let modes: &[usize] = if name == "Ditherbox" {
            &[22, 23, 24]
        } else {
            &[2, 3, 4, 7, 8, 9, 10, 11, 12, 13, 14, 15]
        };
        for rate in [44_100., 192_000.] {
            for single in [false, true] {
                for &index in modes {
                    let active = select(d, index);
                    let direct = select(d, 0);
                    processor.reset();
                    for _ in 0..8 {
                        block::<512>(&mut processor, rate, single, &active, 0.125);
                    }
                    for _ in 0..8 {
                        block::<512>(&mut processor, rate, single, &direct, 0.);
                    }
                    for _ in 0..4 {
                        let samples = block::<512>(&mut processor, rate, single, &active, 0.);
                        let peak = samples
                            .iter()
                            .flatten()
                            .map(|x| x.abs())
                            .fold(0.0, f64::max);
                        assert!(
                            peak < 1e-5,
                            "{name} mode {index} at {rate} Hz, single={single}: {peak}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn adjacent_slope_shaping_emits_exact_codes_and_tracks_normalized_frequency() {
    for (name, steps) in [("DitherMeDiskers", 32768.), ("DitherMeTimbers", 8388608.)] {
        let d = find(name);
        for single in [false, true] {
            for hz in [170., 1390., 6010., 15070., 19650.] {
                for rate in [44100_usize, 48000, 88200, 96000, 176400, 192000] {
                    assert_eq!(d.latency_at(rate as f64), 1);
                    let mut fx = load_small(d);
                    let mut power = 0.;
                    let warm = rate / 20;
                    let phase = std::f64::consts::TAU * hz / rate as f64;
                    for start in (0..2 * warm).step_by(97) {
                        let n = (2 * warm - start).min(97);
                        let mut l: [f64; 97] =
                            std::array::from_fn(|j| 0.5 * ((start + j) as f64 * phase).sin());
                        let mut r = l.map(|x| -x);
                        if single {
                            fx.process_f32(rate as f64, &[], &mut l[..n], &mut r[..n]);
                        } else {
                            fx.process(rate as f64, &[], &mut l[..n], &mut r[..n]);
                        }
                        for (i, (&a, &b)) in l.iter().zip(&r).take(n).enumerate() {
                            assert_eq!((a * steps).fract(), 0.);
                            assert_eq!((b * steps).fract(), 0.);
                            if start + i >= warm {
                                power += a * a + b * b;
                            }
                        }
                    }
                    let level = 10. * (power / warm as f64).log10();
                    // The accumulator adds the rounded middle and subtracts
                    // the next input. Ignoring sub-code rounding, the ideal
                    // transfer is z^-1 (1.125 - z^-1) / (1 - 0.875 z^-1).
                    // The pair of opposite half-amplitude sines has power 1/4.
                    let c = phase.cos();
                    let gain_sq = (1.125 * 1.125 + 1. - 2.25 * c) / (1. + 0.875 * 0.875 - 1.75 * c);
                    let expected = 10. * (0.25 * gain_sq).log10();
                    assert!(
                        (level - expected).abs() < 0.005,
                        "{name} at {rate}, {hz} Hz: {level} vs {expected}"
                    );
                }
            }
        }
    }
}

#[test]
fn high_gloss_tracks_design_ticks_across_short_blocks() {
    // Exact input codes make the modular sequence directly observable.
    let d = find("HighGlossDither");
    let mut reference = Vec::new();
    for rate in [44100_usize, 44101, 48000, 88200, 96000, 176400, 192000] {
        let mut fx = load_small(d);
        let mut frame = 0;
        for n in [1, 3, 97, 256, 13].into_iter().cycle().take(200) {
            let mut l = [0.125; 256];
            let mut r = [-0.125; 256];
            fx.process(rate as f64, &[], &mut l[..n], &mut r[..n]);
            for (left, right) in l.into_iter().zip(r).take(n) {
                let offset = left - 0.125;
                assert_eq!(offset, right + 0.125);
                if rate == 44100 {
                    reference.push(offset);
                }
                assert_eq!(
                    offset,
                    reference[frame * 44100 / rate],
                    "{rate} Hz at {frame}"
                );
                frame += 1;
            }
        }
    }
    assert!(reference.iter().any(|&x| x != 0.));
}

#[test]
fn triangular_dither_keeps_native_word_statistics() {
    for name in ["TPDFDither", "TPDFWide"] {
        for (mode, units) in [(0., 32768.), (1., 8388608.)] {
            let mut reference = Vec::new();
            for rate in [44100, 48000, 88200, 96000, 176400, 192000] {
                let mut fx = load_small(find(name));
                let mut codes = Vec::new();
                for _ in 0..128 {
                    let mut l = [0.125; 127];
                    let mut r = [-0.125; 127];
                    fx.process(f64::from(rate), &[mode, 0.], &mut l, &mut r);
                    for x in l
                        .into_iter()
                        .zip(r)
                        .flat_map(|(a, b)| [a - 0.125, b + 0.125])
                    {
                        let error = x * units;
                        assert!(matches!(error, -1. | 0.), "{name} {rate} Hz error {error}");
                        codes.push(error == -1.);
                    }
                }
                let p = codes.iter().filter(|&&x| x).count() as f64 / codes.len() as f64;
                assert!((p - 0.5).abs() < 0.02, "{name} {rate} Hz {p}");
                if reference.is_empty() {
                    reference = codes;
                } else {
                    assert_eq!(codes, reference, "{name} {rate} Hz");
                }
            }
        }
    }
}

#[test]
fn small_speakers_do_not_turn_a_decayed_filter_tail_into_new_codes() {
    let d = find("Monitoring");
    let mut fx = load_small(d);
    for rate in [44100., 48000., 88200., 96000., 132300., 192000.] {
        let fade = (rate / 500_f64).ceil() as usize;
        for process in [Vst3::process, Vst3::process_f32] {
            fx.reset();
            for (mode, frames, level) in [
                (7, 256, 0.),
                (8, fade / 3, 0.125),
                (7, 1, 0.125),
                (8, fade, -0.0625),
                (8, 1, 0.1875),
            ] {
                let mut l = vec![level; frames];
                let mut r = vec![level * 0.5; frames];
                process(&mut fx, rate, &select(d, mode), &mut l, &mut r);
            }
            let mut last = 0;
            for offset in (0..4096).step_by(256) {
                let mut l = [0.; 256];
                let mut r = l;
                process(&mut fx, rate, &select(d, 8), &mut l, &mut r);
                if let Some(i) = l.iter().zip(r).rposition(|(&a, b)| a != 0. || b != 0.) {
                    last = offset + i;
                }
            }
            // The slowest matched section here (48 kHz) decays in
            // 11.7 ms. Keep the ring-out, allow for a quantization step
            // either way and reject the old 29+ ms stream of new codes.
            assert!(
                last > 10 && last < (rate * 0.015) as usize,
                "{rate} Hz, last code {last}"
            );
        }
    }
}
