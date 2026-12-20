//! Timing, feedback and splice checks against the signed pitch plug-ins.
use super::{Vst3, find, load_small, render_in_blocks};
use std::f64::consts::TAU;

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
                .chunks_exact(1024)
                .all(|chunk| chunk.iter().any(|x| x.abs() > 0.2))
        );
    }
}
