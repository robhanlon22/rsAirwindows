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
                for (i, expected) in [0.0125, -0.004, -0.004].into_iter().enumerate() {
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
    assert_eq!(processor.latency(), 1);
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
            let mut previous = 0.;
            for block in 0..64 {
                let input: [f64; 256] = std::array::from_fn(|i| signal(block * 256 + i));
                let mut left = input;
                let mut right = input.map(|x| -x);
                processor.process(48_000., &select(d, mode), &mut left, &mut right);
                for ((l, r), x) in left.into_iter().zip(right).zip(input) {
                    let error = (l - previous).abs().max((r + previous).abs()) * scale;
                    assert!(
                        error <= 2.000_001,
                        "mode {mode} at {frequency} Hz: {error} steps"
                    );
                    previous = x;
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
            let samples = block::<3>(&mut processor, 48_000., single, &select(d, slew), 0.25);
            assert!(
                samples.iter().flatten().all(|x| x.abs() < 1e-6),
                "{name}: {samples:?}"
            );
        }
    }
}

#[test]
fn returning_to_a_listening_mode_does_not_replay_a_previous_note() {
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
