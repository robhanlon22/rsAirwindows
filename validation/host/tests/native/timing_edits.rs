//! Compare a one-frame edit, a held edit and an identical unchanged
//! render. A long room needs time to fill before a mode change.
use super::{Vst3, find, load_small};
use std::f64::consts::TAU;

fn check(name: &str, id: usize, alternate: bool, values: [f32; 2], onset: f64, limit: f64) {
    let d = find(name);
    let mut fx = load_small(d);
    let menu = d.menu_steps(id) > 0;
    let mut controls: Vec<_> = d
        .params
        .iter()
        .enumerate()
        .map(|(i, p)| {
            if menu && p.name == "Dry/Wet" {
                1.
            } else if alternate && d.menu_steps(i) == 0 {
                [0.57, 0.87, 0.75, 0.24, 0.91, 0.43][i % 6]
            } else {
                p.default
            }
        })
        .collect();
    for rate in [44100., 48000., 96000.] {
        let process = if rate == 48000. {
            Vst3::process_f32
        } else {
            Vst3::process
        };
        let lag = d.latency_at(rate) as usize;
        let warm = lag + (rate * if menu { 0.470 } else { 0.019 }) as usize;
        let length = warm + lag + (rate * 0.008) as usize;
        let [steady, pulse, changed] = [[0, 0], [1, 0], [1, 1]].map(|[event, after]| {
            fx.reset();
            let (mut l, mut r): (Vec<_>, Vec<_>) = (0..length)
                .map(|i| {
                    let w = TAU * i as f64 / rate;
                    if menu {
                        (0.25 * (w * 67.).sin(), -0.25 * (w * 53.).cos())
                    } else {
                        (
                            0.21 * (w * 133.).sin()
                                + 0.135 * (w * 1601.).cos()
                                + 0.087 * (w * 9793.).sin(),
                            -0.24 * (w * 113.).cos() + 0.133 * (w * 619.).sin(),
                        )
                    }
                })
                .unzip();
            for (range, index, size) in [
                (0..warm, 0, 256),
                (warm..warm + 1, event, 1),
                (warm + 1..length, after, 32),
            ] {
                controls[id] = values[index];
                for (a, b) in l[range.clone()]
                    .chunks_mut(size)
                    .zip(r[range].chunks_mut(size))
                {
                    process(&mut fx, rate, &controls, a, b);
                }
            }
            [l, r]
        });
        let mut movement = 0_f64;
        for ch in 0..2 {
            for i in warm..length {
                let difference = (pulse[ch][i] - steady[ch][i]).abs();
                let bound = if i == warm || i == warm + lag {
                    onset
                } else {
                    limit
                };
                assert!(
                    difference < bound,
                    "{name} {id} at {rate} Hz, frame {} differed by {difference}",
                    i - warm
                );
                let sustained = (changed[ch][i] - steady[ch][i]).abs();
                assert!(sustained.is_finite());
                movement = movement.max(sustained);
            }
        }
        assert!(
            movement > 0.005,
            "{name} {id} ignored a sustained change at {rate} Hz"
        );
    }
}

#[test]
fn pulse_edits_start_on_the_current_waveform() {
    for (name, id, old, alternate) in [
        ("Distance2", 0, 1., true),
        ("Distance2", 2, 0., false),
        ("Distance3", 0, 0., false),
        ("Distance3", 2, 1., true),
        ("FromTape", 2, 1., false),
        ("Cans", 2, 1., true),
        ("Melt", 2, 1., false),
        ("MV", 0, 0., false),
        ("MV2", 0, 0., false),
        ("PhaseNudge", 0, 0., false),
        ("Disintegrate", 2, 0., false),
        ("PocketVerbs", 2, 1., false),
        ("DeRez4", 0, 1., true),
        ("DeRez4", 2, 1., false),
        ("DeRez5", 0, 0., false),
        ("DeRez5", 1, 0., false),
        ("DeRez5", 4, 1., false),
        ("SampleDelay", 3, 0., false),
        ("SampleUndelay", 3, 0., false),
        ("Tremolo", 1, 1., false),
        ("Verbity2", 2, 0., false),
    ] {
        check(name, id, alternate, [old, 1. - old], 0.004, 0.012);
    }
}

#[test]
fn a_quick_return_cannot_complete_a_long_tape_or_room_move() {
    for (name, id, old, alternate) in [
        ("Melt", 0, 0., false),
        ("PocketVerbs", 1, 0., false),
        ("TapeDelay", 2, 0., true),
        ("CrunchCoat", 2, 1., false),
        ("Disintegrate", 3, 1., true),
        ("ToTape6", 4, 1., true),
    ] {
        check(name, id, alternate, [old, 1. - old], 0.001, 0.002);
    }
    // Near maximum Sustain, a later recirculation can diverge even
    // after a tiny perturbation. Check the splice at the edit itself.
    check("CloudCoat", 1, false, [1., 0.], 0.001, 1.);
    // A fast-moving head can still shift the phase of high-frequency
    // audio on its first tick. It should reverse from there.
    for (name, id, alternate) in [
        ("Flutter", 0, false),
        ("Flutter2", 0, true),
        ("ToTape6", 3, true),
    ] {
        check(name, id, alternate, [1., 0.], 0.02, 0.02);
    }
}

#[test]
fn changing_a_live_room_does_not_splice_the_returns() {
    for (name, a, b) in [("PocketVerbs", 3, 5), ("NonlinearSpace", 1, 0)] {
        let d = find(name);
        let values = [a, b].map(|i| d.menu_value(0, i).expect("room mode") as f32);
        check(name, 0, true, values, 0.005, 0.012);
    }
}

#[test]
fn clock_edits_cannot_create_audio_during_silence() {
    for (name, id) in [
        ("DeRez4", 0),
        ("DeRez5", 1),
        ("Distance2", 0),
        ("PhaseNudge", 0),
        ("Cans", 2),
        ("PocketVerbs", 1),
        ("NonlinearSpace", 0),
    ] {
        let d = find(name);
        let mut fx = load_small(d);
        let mut params: Vec<_> = d.params.iter().map(|p| p.default).collect();
        for rate in [44100., 96000.] {
            for process in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                for block in 0..32 {
                    params[id] = if block % 2 == 0 { 0. } else { 1. };
                    let [mut l, mut r] = [[0.; 23]; 2];
                    process(&mut fx, rate, &params, &mut l, &mut r);
                    for sample in l.into_iter().chain(r) {
                        assert!(
                            sample.abs() < 1e-5,
                            "{name} at {rate} Hz, block {block} emitted {sample}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn one_tick_cannot_leave_a_pitch_excursion_or_detune_a_filter() {
    for (name, id, old, alternate) in [
        ("RingModulator", 0, 1., true),
        ("RingModulator", 1, 1., true),
        ("RingModulatorMono", 0, 1., true),
        ("Vibrato", 0, 1., true),
        ("Vibrato", 2, 1., true),
        ("Vibrato", 3, 1., true),
        ("Dattorro", 0, 1., true),
        ("Suzan", 0, 1., false),
        ("GlitchShifter", 0, 1., true),
        ("GlitchShifter", 1, 0., true),
        ("PitchNasty", 0, 0., true),
        ("PitchNasty", 1, 1., true),
        ("TripleSpread", 0, 0., true),
        ("DeRez5", 0, 0., true),
        ("DeRez5", 1, 1., true),
    ] {
        check(name, id, alternate, [old, 1. - old], 0.004, 0.006);
    }
}

#[test]
fn a_reversed_speed_edit_leaves_the_original_vibrato_head_in_phase() {
    // With Speed at zero the old head reads about 8000 design ticks
    // back. Advancing it once at maximum speed skips most of the line.
    let mut fx = load_small(find("Vibrato"));
    for process in [Vst3::process, Vst3::process_f32] {
        for rate in [44100., 48000., 96000.] {
            let warm = (rate * 0.2) as usize;
            let mut render = |speed| {
                fx.reset();
                let mut left: Vec<_> = (0..warm + 512)
                    .map(|i| 0.25 * (TAU * 131. * i as f64 / rate).sin())
                    .collect();
                let mut right = left.clone();
                for (span, value) in [
                    (0..warm, 0.),
                    (warm..warm + 1, speed),
                    (warm + 1..warm + 512, 0.),
                ] {
                    for (l, r) in left[span.clone()]
                        .chunks_mut(257)
                        .zip(right[span].chunks_mut(257))
                    {
                        process(&mut fx, rate, &[value, 1., 0., 0., 1.], l, r);
                    }
                }
                left
            };
            let steady = render(0.);
            let pulse = render(1.);
            assert!((steady[warm] - pulse[warm]).abs() < 0.006);
            for i in warm + 1..warm + 512 {
                assert_eq!(steady[i], pulse[i], "Vibrato at {rate} Hz, frame {i}");
            }
        }
    }
}
