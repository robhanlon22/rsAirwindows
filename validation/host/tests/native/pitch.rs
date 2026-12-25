//! Timing, feedback and splice checks against the signed pitch plug-ins.
use super::{Vst3, find, load_small, render_in_blocks};
use std::f64::consts::TAU;

#[test]
fn tight_windows_keep_the_short_audible_splice() {
    // At 99% Tightness a held tone breaks into short grains. The RMS
    // second difference measures their edges without requiring two
    // crossing searches to pick the same sample. At the design rate,
    // original C++ gives 0.102 / 0.032, or 0.042 / 0.021 with just the
    // tap order corrected. The old long fades gave 0.017 / 0.0038.
    for (name, params, expected) in [
        ("GlitchShifter", &[0.5, 0.875, 0.99, 0., 1.][..], 0.03..0.12),
        ("TripleSpread", &[1., 0.99, 1.][..], 0.01..0.04),
    ] {
        let tone = |hz: f64| {
            (0..22_050)
                .map(|i| 0.25 * (TAU * hz * f64::from(i) / 44100.).sin())
                .collect::<Vec<_>>()
        };
        for single in [false, true] {
            let mut left = tone(997.);
            let mut right = tone(641.);
            render_in_blocks(
                find(name),
                params,
                single,
                44100.,
                256,
                &mut left,
                &mut right,
            );
            let edges = left[11_025..].windows(3);
            let n = edges.len() as f64;
            let energy: f64 = edges.map(|s| (s[0] - 2. * s[1] + s[2]).powi(2)).sum();
            let rms = (energy / n).sqrt();
            assert!(expected.contains(&rms), "{name} splice RMS {rms}");
        }
    }
}

#[test]
fn centered_pitch_returns_one_attack_across_a_full_window() {
    for (name, params) in [
        ("GlitchShifter", &[0.5, 0.5, 0., 0., 1.][..]),
        ("TripleSpread", &[0.5, 0., 1.][..]),
    ] {
        let mut left = vec![0.; 67_000];
        left[0] = 0.25;
        let mut right = left.clone();
        render_in_blocks(
            find(name),
            params,
            false,
            44100.,
            127,
            &mut left,
            &mut right,
        );
        for channel in [&left, &right] {
            assert!(channel[1] > 0.21, "{name} lost the attack");
            assert!(
                channel[128..].iter().all(|s| s.abs() < 1e-6),
                "{name} replayed an old attack"
            );
        }
    }
}

#[test]
fn widening_after_silence_does_not_restore_stale_audio() {
    for (name, start, control) in [
        ("GlitchShifter", &[0.5, 0.875, 0., 0., 1.][..], 2),
        ("TripleSpread", &[0.875, 0., 1.][..], 1),
    ] {
        let mut effect = load_small(find(name));
        for process in [Vst3::process, Vst3::process_f32] {
            effect.reset();
            let mut params = start.to_vec();
            for block in 0..320 {
                let mut left = [0.; 509];
                if block < 18 {
                    left.fill(0.25);
                }
                let mut right = left.map(|s| -s);
                params[control] = if (18..154).contains(&block) { 1. } else { 0. };
                process(&mut effect, 44100., &params, &mut left, &mut right);
                if block >= 154 {
                    assert!(
                        left.iter().chain(&right).all(|x| x.abs() < 1e-6),
                        "{name} replayed block {block}"
                    );
                }
            }
        }
    }
}

#[test]
fn alternating_samples_cannot_trigger_runaway_prediction() {
    for (name, params) in [
        ("GlitchShifter", &[0.5, 0.5, 0.5, 0., 1.][..]),
        ("GlitchShifter", &[0.5, 0.875, 0.95, 1., 1.][..]),
        ("TripleSpread", &[0.5, 0.5, 1.][..]),
    ] {
        for single in [false, true] {
            let mut left: Vec<_> = (0..70_000)
                .map(|i| if i % 2 == 0 { 0.125 } else { -0.125 })
                .collect();
            let mut right: Vec<_> = left.iter().map(|x| -x).collect();
            render_in_blocks(
                find(name),
                params,
                single,
                44100.,
                313,
                &mut left,
                &mut right,
            );
            for channel in [&left, &right] {
                let peak = channel.iter().map(|s| s.abs()).fold(0., f64::max);
                assert!(channel.iter().all(|s| s.is_finite()));
                assert!(
                    (0.01..0.25).contains(&peak),
                    "{name} {params:?} peaked at {peak}"
                );
            }
        }
    }
}

#[test]
fn glitch_shifter_tracks_the_displayed_interval_and_trim() {
    let desc = find("GlitchShifter");
    for (note, trim, expected_hz) in [
        (-12, 0., 55.),
        (-12, 0.5, 110.),
        (-7, 0.5, 146.83238),
        (4, 0.5, 277.18263),
        (12, 0.5, 440.),
        (12, 1., 880.),
    ] {
        let control = desc
            .parse_display(0, &note.to_string())
            .expect("valid semitones") as f32;
        let params = [control, trim, 0., 0., 1.];
        for rate in [44100usize, 48000, 88200, 96000, 176400, 192000] {
            let hz = rate as f64;
            let mut left: Vec<_> = (0..rate * 2)
                .map(|i| 0.25 * (i as f64 * TAU * 220. / hz).sin())
                .collect();
            let mut right = left.clone();
            render_in_blocks(desc, &params, false, hz, 509, &mut left, &mut right);
            // Measure settled periods before the first splice. Rising voices
            // enter when the read head reaches the first recorded sample.
            let arrival = if expected_hz > 220. {
                65536. * 220. / expected_hz
            } else {
                0.
            };
            let start =
                desc.latency_at(hz) as usize + ((arrival + 64.) * hz / 44100.).ceil() as usize;
            let mut rises = left[start..start + rate / 10]
                .windows(2)
                .enumerate()
                .filter(|(_, w)| w[0] < 0. && w[1] >= 0.)
                .map(|(index, w)| index as f64 - w[0] / (w[1] - w[0]));
            let first = rises.next().expect("at least one rising zero crossing");
            let (periods, last) = rises.enumerate().last().expect("at least two rising edges");
            let actual = (periods + 1) as f64 * hz / (last - first);
            assert!(
                (actual - expected_hz).abs() < 0.01,
                "{rate} Hz, Note {note}, Trim {trim}: {actual} Hz"
            );
        }
    }
}

#[test]
fn crossing_matches_stay_in_phase_across_repeated_upward_splices() {
    let mut left: Vec<_> = (0..360_000)
        .map(|i| 0.25 * (f64::from(i) * TAU * 220. / 88_200.).sin())
        .collect();
    let mut right = left.clone();
    render_in_blocks(
        find("GlitchShifter"),
        &[1., 0.5, 0., 0., 1.],
        true,
        88200.,
        499,
        &mut left,
        &mut right,
    );
    // A 440 Hz sine at this level steps by at most 0.00784.
    for channel in [&left, &right] {
        let settled = &channel[70_000..];
        assert!(settled.windows(2).all(|w| (w[1] - w[0]).abs() < 0.016));
        assert!(
            settled
                .as_chunks::<1024>()
                .0
                .iter()
                .all(|chunk| chunk.iter().any(|x| x.abs() > 0.2))
        );
    }
}

#[test]
fn a_one_ulp_bend_cannot_jump_to_an_old_crossing() {
    // Exercise the actual delayed return. Just above zero pitch the
    // upward head wraps to the recording's oldest eligible crossing.
    // Just below zero it stays beside the write head. Reversing a
    // detune can also bring both moving heads back to that boundary.
    for (name, control, settings) in [
        ("TripleSpread", 0, &[0.5, 0.5, 1.][..]),
        ("TripleSpread", 0, &[0.75, 0.87, 0.75][..]),
        ("TripleSpread", 0, &[0.25, 0.87, 0.75][..]),
        ("GlitchShifter", 1, &[0.5, 0.5, 0.5, 0., 1.][..]),
        ("PitchNasty", 1, &[0.5, 0.5, 0.5, 0., 1., 1.][..]),
    ] {
        let d = find(name);
        let mut fx = load_small(d);
        for rate in [44100usize, 48000, 88200, 96000, 176400, 192000] {
            let hz = rate as f64;
            let warm = rate / 75;
            let n = warm + d.latency_at(hz) as usize + rate / 62;
            let source: Vec<_> = (0..n)
                .map(|i| {
                    let w = TAU * i as f64 / hz;
                    [
                        0.2 * (w * 19780.).sin() + 0.3 * (w * 375.).cos() + 0.4 * (w * 4920.).sin(),
                        0.29 * (w * 17990.).cos() - 0.43 * (w * 270.).sin(),
                    ]
                })
                .collect();
            for process in [Vst3::process, Vst3::process_f32] {
                let mut render = |value: f32| {
                    fx.reset();
                    let (mut l, mut r): (Vec<_>, Vec<_>) =
                        source.iter().map(|&[a, b]| (a, b)).unzip();
                    let mut p = settings.to_vec();
                    for (a, b) in l[..warm].chunks_mut(233).zip(r[..warm].chunks_mut(233)) {
                        process(&mut fx, hz, &p, a, b);
                    }
                    p[control] = value;
                    for (a, b) in l[warm..].chunks_mut(64).zip(r[warm..].chunks_mut(64)) {
                        process(&mut fx, hz, &p, a, b);
                    }
                    l.extend(r);
                    l
                };
                let target = 1. - settings[control];
                let base = render(target);
                assert!(base.iter().any(|x| x.abs() > 0.1));
                for adjacent in [target.next_down(), target.next_up()] {
                    let edited = render(adjacent);
                    let peak = base
                        .iter()
                        .zip(edited)
                        .map(|(&x, y)| (x - y).abs())
                        .fold(0., f64::max);
                    assert!(
                        peak < 0.0005,
                        "{name} {adjacent} at {rate} Hz jumped {peak}"
                    );
                }
            }
        }
    }
}

#[test]
fn moving_heads_use_continuous_curvature_across_whole_taps() {
    // On an alternating input the signed second difference changes
    // polarity on every sample. Choose commands around an integer tap
    // on frame 127, or a sub-ULP head advance near unison.
    let slow = 0.32_f64.powi(10);
    let detune = (0.5 - 0.5 * (3.0_f64 * 40. / 128.).sqrt()) as f32;
    for (name, settings, control) in [
        (
            "GlitchShifter",
            &[0.5_f32, 0.5 - 3. / 128., 0.5, 0., 1.][..],
            1,
        ),
        ("TripleSpread", &[0.5 - 12. * 3. / 128., 0.5, 1.], 0),
        (
            "StereoChorus",
            &[0., (180. * slow / (1. - (slow * 127.).sin())) as f32],
            1,
        ),
        (
            "Chorus",
            &[0., (8.0_f64 / (2. * 8176. * 0.499)).powf(0.25) as f32, 1.],
            1,
        ),
        (
            "ChorusEnsemble",
            &[0., (9.0_f64 / (2. * 8176. * 0.12)).cbrt() as f32, 1.],
            1,
        ),
        ("Ensemble", &[0., 0.8112395, 1., 1.], 1),
        (
            "ADT",
            &[1., (8.0_f64 / 4790.).powf(0.25) as f32, 1., 0., 0.5, 1.],
            1,
        ),
        ("Vibrato", &[0., 0.1, 0., 0., 1.], 1),
        ("StereoDoubler", &[detune, 1.], 0),
        ("Doublelay", &[detune, 0., 0., 0., 1.], 0),
        ("StereoDoubler", &[0.5, 1.], 0),
        ("Doublelay", &[0.5, 0., 0., 0., 1.], 0),
    ] {
        let mut fx = load_small(find(name));
        for process in [Vst3::process, Vst3::process_f32] {
            let mut render = |v| {
                fx.reset();
                let mut p = settings.to_vec();
                p[control] = v;
                let mut left: [f64; 128] =
                    std::array::from_fn(|i| if i % 2 == 0 { 0.125 } else { -0.125 });
                let mut right = left;
                process(&mut fx, 44100., &p, &mut left, &mut right);
                [left, right]
            };
            let x = settings[control];
            let base = render(x);
            assert!(base.iter().flatten().any(|x| x.abs() > 0.01));
            for other in [x.next_down(), x.next_up()] {
                let shifted = render(other);
                let peak = base
                    .iter()
                    .flatten()
                    .zip(shifted.into_iter().flatten())
                    .map(|(&a, b)| (a - b).abs())
                    .fold(0., f64::max);
                assert!(peak < 0.00001, "{name} {x} to {other} changed by {peak}");
            }
        }
    }
}

#[test]
fn tightness_edits_keep_the_pitched_voice_running() {
    // At unison the active tap stays at the writer, masking jumps
    // caused by a moving tap leaving a newly shortened window.
    for (name, controls, index) in [
        ("GlitchShifter", &[0.5_f32, 1., 0.87, 0., 1.][..], 2),
        ("TripleSpread", &[0.75, 0.5, 1.][..], 1),
    ] {
        let d = find(name);
        let mut fx = load_small(d);
        for process in [Vst3::process, Vst3::process_f32] {
            for rate in [44100usize, 48000, 96000] {
                let hz = rate as f64;
                let warm = rate * 13 / 8;
                let lag = d.latency_at(hz) as usize;
                for step in [1, 32] {
                    fx.reset();
                    let mut p = controls.to_vec();
                    let mut l: Vec<_> = (0..warm + lag + rate / 4)
                        .map(|i| 0.25 * (TAU * 137. * i as f64 / hz).sin())
                        .collect();
                    let mut r = l.clone();
                    for (a, b) in l[..warm].chunks_mut(509).zip(r[..warm].chunks_mut(509)) {
                        process(&mut fx, hz, &p, a, b);
                    }
                    for (i, (a, b)) in l[warm..]
                        .chunks_mut(step)
                        .zip(r[warm..].chunks_mut(step))
                        .enumerate()
                    {
                        let tick = (i * step * 44100 / rate) % 2048;
                        let amount = tick.min(2048 - tick) as f32 / 1024.;
                        p[index] = controls[index] + (1. - controls[index]) * amount;
                        process(&mut fx, hz, &p, a, b);
                    }
                    for channel in [&l, &r] {
                        let output = &channel[warm + lag - 1..];
                        let peak = output
                            .windows(2)
                            .map(|p| (p[1] - p[0]).abs())
                            .fold(0., f64::max);
                        assert!(
                            peak < 0.026,
                            "{name} {rate} Hz, {step}-frame edits stepped by {peak}"
                        );
                        assert!(output.iter().any(|x| x.abs() > 0.2));
                    }
                }
            }
        }
    }
}
