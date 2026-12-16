//! Delay taps, modulation filters and pitch transitions.
use super::{find, render_in_blocks};

#[test]
fn doublelay_returns_one_echo_per_channel_at_the_requested_time() {
    let desc = find("Doublelay");
    for single in [false, true] {
        for (rate, period, taps) in [
            (44_100., 1, [5_512, 11_024]),
            (96_000., 2, [5_999, 11_999]),
            (132_300., 3, [5_512, 11_024]),
            (192_000., 4, [5_999, 11_999]),
        ] {
            // Strike on the internal clock. At higher rates the host
            // interpolator reaches each new endpoint one tick later.
            let mut left = vec![0.; 15_000 * period];
            left[period - 1] = 0.25;
            let mut right = left.clone();
            render_in_blocks(
                desc,
                &[0.5, 0.125, 0.25, 0., 1.],
                single,
                rate,
                127,
                &mut left,
                &mut right,
            );
            for (out, tap) in [&left, &right].into_iter().zip(taps) {
                let expected = (tap + 2 + usize::from(period > 1)) * period - 1;
                assert!(out[..=expected - period].iter().all(|x| x.abs() < 1e-4));
                assert!(out[expected].abs() > 0.2);
                assert!(
                    out[expected + 1800 * period..]
                        .iter()
                        .all(|x| x.abs() < 0.005)
                );
            }
        }
    }
}

#[test]
fn stereo_doubler_keeps_one_attack_per_voice_on_either_side_of_center() {
    for detune in [0., 0.4999, 0.5, 0.5001, 1.] {
        let mut left = vec![0.; 5000];
        left[0] = 0.25;
        let mut right = left.clone();
        render_in_blocks(
            find("StereoDoubler"),
            &[detune, 1.],
            false,
            44_100.,
            113,
            &mut left,
            &mut right,
        );
        for (out, prompt) in [(&left, detune <= 0.5), (&right, detune >= 0.5)] {
            let attack = |x: &f64| x.abs() > 0.1;
            assert_eq!(out[..128].iter().any(attack), prompt, "{detune}");
            assert_eq!(out[1800..].iter().any(attack), !prompt, "{detune}");
        }
    }
}

#[test]
fn stereo_doubler_changes_heads_without_a_step_in_a_low_tone() {
    for single in [false, true] {
        let mut left: Vec<_> = (0..200_000)
            .map(|i| 0.25 * (std::f64::consts::TAU * 0.004 * f64::from(i)).sin())
            .collect();
        let mut right = left.clone();
        render_in_blocks(
            find("StereoDoubler"),
            &[0., 1.],
            single,
            44_100.,
            509,
            &mut left,
            &mut right,
        );
        for out in [&left, &right] {
            // Each settled voice advances by at most 1.025 input frames.
            // The sine's maximum step is 0.00645 before interpolation.
            assert!(out[5000..].windows(2).all(|w| (w[1] - w[0]).abs() < 0.008));
            assert!(out[5000..].iter().any(|x| x.abs() > 0.2));
        }
    }
}

#[test]
fn doublelay_feedback_cannot_integrate_a_held_note_or_dc() {
    for single in [false, true] {
        for frequency in [0., 20., 22_050.] {
            let mut left = vec![0.; 88_200];
            for (i, sample) in left[..22_050].iter_mut().enumerate() {
                *sample = 0.125 * (std::f64::consts::TAU * i as f64 * frequency / 44_100.).cos();
            }
            let mut right = left.clone();
            render_in_blocks(
                find("Doublelay"),
                &[0.5, 0., 0., 1., 1.],
                single,
                44_100.,
                197,
                &mut left,
                &mut right,
            );
            for out in [&left, &right] {
                assert!(out.iter().all(|v| v.abs() < 0.9), "{frequency}");
                assert!(out[66_150..].iter().all(|v| v.abs() < 1e-4), "{frequency}");
            }
        }
    }
}

#[test]
fn modulation_filters_do_not_convert_alternating_input_into_dc() {
    for name in [
        "Chorus",
        "ChorusEnsemble",
        "Doublelay",
        "Ensemble",
        "StereoChorus",
        "StereoDoubler",
        "Vibrato",
    ] {
        let desc = find(name);
        let controls: Vec<_> = desc.params.iter().map(|p| p.default).collect();
        let mut left = vec![0.125; 44_100];
        for frame in left.chunks_exact_mut(2) {
            frame[1] = -0.125;
        }
        let mut right = left.clone();
        render_in_blocks(desc, &controls, false, 44_100., 113, &mut left, &mut right);
        for out in [&left[22_050..], &right[22_050..]] {
            let mean = out.iter().sum::<f64>() / out.len() as f64;
            assert!(
                mean.abs() < 0.001 && out.iter().all(|x| x.abs() < 0.5),
                "{name}, mean = {mean}"
            );
        }
    }
}
