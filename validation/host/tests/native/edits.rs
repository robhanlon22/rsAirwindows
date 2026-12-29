//! A one-frame excursion to the opposite endpoint and back, compared
//! with an otherwise identical render that holds the initial setting.
use super::{find, load};
use airwindows_host::{MAX_FRAMES, Vst3};

/// Largest absolute change at the edit, at reported latency, and over
/// the entire response through eight milliseconds after that latency.
pub(super) fn pulse(name: &str, index: usize, rate: f64, from: f32, split: bool) -> [f64; 3] {
    pulse_at(name, index, rate, from, split, None)
}

/// Pin the input phase independently of the reported output delay.
pub(super) fn pulse_at(
    name: &str,
    index: usize,
    rate: f64,
    from: f32,
    split: bool,
    warm: Option<usize>,
) -> [f64; 3] {
    let d = find(name);
    let mut fx = load(d);
    let lag = (d.latency_at(rate) as usize).min(32768);
    let warm = warm.unwrap_or(lag + (rate * 0.019) as usize);
    let len = warm + lag + (rate * 0.008) as usize;
    let input: (Vec<_>, Vec<_>) = (0..len)
        .map(|i| {
            let w = std::f64::consts::TAU * i as f64 / rate;
            (
                0.21 * (w * 133.).sin() + 0.135 * (w * 1601.).cos() + 0.087 * (w * 9793.).sin(),
                -0.24 * (w * 113.).cos() + 0.133 * (w * 619.).sin(),
            )
        })
        .unzip();
    let mut p: Vec<_> = d
        .params
        .iter()
        .enumerate()
        .map(|(i, param)| {
            if split && d.menu_steps(i) == 0 {
                [0.57, 0.87, 0.75, 0.24, 0.91, 0.43][i % 6]
            } else {
                param.default
            }
        })
        .collect();
    let mut peaks = [0_f64; 3];
    for process in [Vst3::process, Vst3::process_f32] {
        let [held, edited] = [from, 1. - from].map(|value| {
            fx.reset();
            let (mut l, mut r) = input.clone();
            p[index] = from;
            for (a, b) in l[..warm]
                .chunks_mut(MAX_FRAMES)
                .zip(r[..warm].chunks_mut(MAX_FRAMES))
            {
                process(&mut fx, rate, &p, a, b);
            }
            p[index] = value;
            process(&mut fx, rate, &p, &mut l[warm..=warm], &mut r[warm..=warm]);
            p[index] = from;
            for (a, b) in l[warm + 1..]
                .chunks_mut(32)
                .zip(r[warm + 1..].chunks_mut(32))
            {
                process(&mut fx, rate, &p, a, b);
            }
            [l, r]
        });
        for (a, b) in held.iter().zip(&edited) {
            for (i, (x, y)) in a[warm..].iter().zip(&b[warm..]).enumerate() {
                let delta = (x - y).abs();
                assert!(delta.is_finite(), "{name} index {index} at {rate} Hz");
                if i == 0 {
                    peaks[0] = peaks[0].max(delta);
                }
                if i == lag {
                    peaks[1] = peaks[1].max(delta);
                }
                peaks[2] = peaks[2].max(delta);
            }
        }
    }
    peaks
}

#[test]
fn alternating_shelves_follow_a_single_edit_without_a_gain_step() {
    for (name, index) in [("Baxandall", 1), ("Baxandall2", 0), ("Baxandall3", 2)] {
        for rate in [44_100., 48_000., 96_000.] {
            let [start, delayed, peak] = pulse(name, index, rate, 1., true);
            assert!(
                start.max(delayed) < 0.01 && peak < 0.02,
                "{name} at {rate} Hz: {start}, {delayed}, {peak}"
            );
        }
    }
}

#[test]
fn a_brief_gain_edit_cannot_leave_a_second_jump() {
    for (name, index) in [
        ("Aura", 1),
        ("BassAmp", 0),
        ("BezEQ2", 2),
        ("Bite", 0),
        ("Coils2", 2),
        ("Console6Buss", 0),
        ("ConsoleR", 0),
        ("ConsoleRMono", 0),
        ("DarkNoise", 0),
        ("EdIsDim", 0),
        ("Exciter", 1),
        ("Floor", 1),
        ("HipCrush", 9),
        ("Mackity", 0),
        ("Pafnuty2", 9),
        ("Remap", 1),
        ("RetroBass", 0),
        ("Righteous4", 0),
        ("Silken", 0),
        ("StereoFX", 0),
        ("Trianglizer", 0),
        ("UnBox", 0),
    ] {
        for rate in [44100., 48000., 96000.] {
            for (from, split) in [(0., false), (1., false), (0., true), (1., true)] {
                let [first, aligned, peak] = pulse(name, index, rate, from, split);
                assert!(
                    first.max(aligned) < 0.01 && peak < 0.015,
                    "{name} control {index} at {rate} Hz from {from} split={split}: {first} {aligned} {peak}"
                );
            }
        }
    }
}

#[test]
fn console_band_and_gate_reversals_cannot_outlive_the_trim() {
    for (name, index) in [
        ("ConsoleHChannel", 0),
        ("ConsoleHBuss", 3),
        ("ConsoleHPre", 18),
        ("ConsoleX2Channel", 10),
        ("ConsoleX2Buss", 8),
        ("ConsoleX2Pre", 10),
        ("ConsoleXChannel", 1),
        ("ConsoleXPre", 1),
        ("ConsoleXBuss", 1),
        ("ConsoleXChannel", 14),
        ("ConsoleXPre", 15),
        ("ConsoleXBuss", 14),
        ("ConsoleX3", 12),
        ("ConsoleX3Mono", 12),
        ("ConsoleX3Mono", 19),
    ] {
        for rate in [44100., 48000., 96000.] {
            for (from, split) in [(0., false), (1., false), (0., true), (1., true)] {
                let [first, aligned, peak] = pulse(name, index, rate, from, split);
                assert!(
                    first.max(aligned) < 0.01 && peak < 0.03,
                    "{name} control {index} at {rate} Hz from {from} split={split}: {first} {aligned} {peak}"
                );
            }
        }
    }
}

#[test]
fn changing_word_length_with_loss_engaged_limits_the_first_step() {
    for name in [
        "Beam",
        "Dark",
        "NotJustAnotherDither",
        "PaulDither",
        "PaulWide",
        "RawGlitters",
        "RawTimbers",
        "SpatializeDither",
        "TPDFDither",
        "TPDFWide",
        "TapeDither",
        "VinylDither",
    ] {
        for rate in [44100., 48000., 96000.] {
            for from in [0., 1.] {
                let [first, aligned, peak] = pulse(name, 0, rate, from, true);
                if matches!(name, "Beam" | "Dark" | "NotJustAnotherDither") {
                    // Restoring the previous resolution on the next
                    // sample must also restore its live slope or bins.
                    assert!(peak < 0.0002, "{name} at {rate} Hz: {peak}");
                }
                assert!(
                    first.max(aligned) < 0.002,
                    "{name} at {rate} Hz: {first} {aligned}"
                );
            }
        }
    }
}

#[test]
fn short_excursions_keep_the_live_preamp_and_capture_histories() {
    for (name, index) in [
        ("Apicolypse", 2),
        ("Calibre", 2),
        ("Cider", 2),
        ("Crystal", 2),
        ("Elation", 2),
        ("Luxor", 2),
        ("Neverland", 2),
        ("Precious", 2),
        ("BussColors4", 0),
        ("BussColors4", 1),
        ("BitGlitter", 1),
        ("Pockey2", 0),
        ("Distortion", 1),
        ("ElectroHat", 0),
        ("ElectroHat", 1),
    ] {
        for rate in [44_100., 48_000., 96_000.] {
            for (from, split) in [(0., false), (0., true), (1., false), (1., true)] {
                let [first, aligned, peak] = pulse(name, index, rate, from, split);
                assert!(
                    peak < 0.004 && first.max(aligned) < 0.003,
                    "{name} {index} {rate} {from} {split}: {first} {aligned} {peak}"
                );
            }
        }
    }
}

#[test]
fn pockey2_rejects_an_isolated_period_change_at_every_capture_phase() {
    let mut fx = load(find("Pockey2"));
    // Straddle a real integer hold boundary near half travel at each
    // rate. A one-frame excursion must not rephase every later hold.
    for (rate, frames) in [(44_100., 4.), (48_000., 4.), (96_000., 8.), (192_000., 17.)] {
        let boundary = (frames * 44_100_f64 / (32. * rate)).cbrt();
        let mut base = boundary as f32;
        if f64::from(base) < boundary {
            base = base.next_up();
        }
        let other = base.next_down();
        for process in [Vst3::process, Vst3::process_f32] {
            for warm in 640..658 {
                let mut take = |edit, after| {
                    fx.reset();
                    let mut l: Vec<_> = (0..warm + 768)
                        .map(|i| 0.4 * (std::f64::consts::TAU * 4920. * i as f64 / rate).sin())
                        .collect();
                    let mut r: Vec<_> = l.iter().map(|x| -x).collect();
                    for (start, end, value) in [
                        (0, warm, base),
                        (warm, warm + 1, edit),
                        (warm + 1, warm + 768, after),
                    ] {
                        process(
                            &mut fx,
                            rate,
                            &[value, 0.66, 1.],
                            &mut l[start..end],
                            &mut r[start..end],
                        );
                    }
                    [l, r]
                };
                let held = take(base, base);
                let difference = |result: [Vec<f64>; 2]| {
                    held.iter()
                        .zip(&result)
                        .flat_map(|(a, b)| a[warm + 512..].iter().zip(&b[warm + 512..]))
                        .map(|(x, y)| (x - y).abs())
                        .fold(0., f64::max)
                };
                let pulse = difference(take(other, base));
                assert!(pulse < 1e-6, "{rate} Hz, frame {warm}: {pulse}");
                assert!(difference(take(other, other)) > 0.1);
            }
        }
    }
}

#[test]
fn a_single_offset_edit_cannot_expose_the_coarsest_float_grid() {
    for rate in [44_100., 48_000., 96_000.] {
        for from in [0., 1.] {
            let [_, _, peak] = pulse("DitherFloat", 0, rate, from, true);
            assert!(peak < 0.0003, "{rate} {from}: {peak}");
        }
    }
}

#[test]
fn a_crossover_pulse_can_return_to_the_previous_capture_clock() {
    for (name, indices, limit) in [
        ("BezEQ", &[1, 3][..], 0.0001),
        ("BezEQ2", &[1, 3], 0.003),
        ("BezEQ3", &[4, 5, 6, 7], 0.0001),
        ("BezEQ4", &[4, 5, 6, 7], 0.0001),
    ] {
        for &index in indices {
            for rate in [44_100., 48_000., 96_000.] {
                for from in [0., 1.] {
                    let [_, _, peak] = pulse(name, index, rate, from, true);
                    assert!(peak < limit, "{name} {index} {rate} {from}: {peak}");
                }
            }
        }
    }
}
