//! Delay taps, modulation filters and pitch transitions.
use super::{find, load_small, render_in_blocks};

#[test]
fn galactic_vibe_returns_the_impulse_at_frame_two_after_phase_wrap() {
    for single in [false, true] {
        let mut vibe = load_small(find("GalacticVibe"));
        let mut left = [0.0; 3];
        let mut right = [1.0, 0.0, 0.0];
        // Phase starts at 3 and advances by 0.4294967295 * 0.001 at
        // maximum Drift. Place the impulse on the actual first wrap.
        // A tiny prefill keeps denormal protection out of this null.
        let advance = if single {
            airwindows_host::Vst3::process_f32
        } else {
            airwindows_host::Vst3::process
        };
        let priming = ((std::f64::consts::TAU - 3.) / (0.4294967295 * 0.001)).floor() as usize;
        for chunk in (0..priming).step_by(512) {
            let frames = (priming - chunk).min(512);
            advance(
                &mut vibe,
                44100.,
                &[1., 1.],
                &mut [1e-20; 512][..frames],
                &mut [1e-20; 512][..frames],
            );
        }
        // After the wrap, move the right tap to the preceding float
        // below 254. Adding a write cursor before truncation rounds up.
        for (frames, drift) in [(0..1, 1.), (1..3, 0.027)] {
            let l = &mut left[frames.clone()];
            let r = &mut right[frames];
            advance(&mut vibe, 44100., &[drift, 1.], l, r);
        }
        let tolerance = if single { 2.0e-7 } else { 1.0e-12 };
        assert!(right[0].abs() < tolerance, "{right:?}");
        assert!(right[1].abs() < tolerance, "{right:?}");
        assert!((right[2] - 1.0).abs() < tolerance, "{right:?}");
    }
}

#[test]
fn doublelay_returns_one_echo_per_channel_at_the_requested_time() {
    let desc = find("Doublelay");
    for single in [false, true] {
        for rate in [
            44_100., 48_000., 88_199., 88_200., 96_000., 132_300., 192_000.,
        ] {
            // Cover every input phase of the old clock, including a
            // transient just before and just after a block boundary.
            for origin in 125..129 {
                // Keep the denormal guard from adding DC to the
                // long tail used for the signed impulse moment.
                let mut left = vec![1e-16; (rate * 0.32) as usize];
                left[origin] = 0.25;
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
                for (out, time) in [(&left, 0.125), (&right, 0.25)] {
                    // The echo and the unison triplet are both on the design grid.
                    let expected = origin
                        + (((time * 44099.0_f64).floor() + 1.) * rate / 44100.).round() as usize;
                    let radius = (rate * 0.00004).ceil() as usize;
                    // A centered delay borrows at most 12 frames at
                    // 48 kHz. At higher rates there are three per
                    // read. Also account for the unison head and rounding.
                    let support = if (44100.0..70000.).contains(&rate) && rate != 44100. {
                        14
                    } else {
                        7
                    };
                    assert!(out[..expected - support].iter().all(|x| x.abs() < 1e-4));
                    let area = out[expected - support..expected + (rate * 0.02) as usize]
                        .iter()
                        .sum::<f64>();
                    assert!(
                        (area - 0.25).abs() < 2e-4,
                        "{rate} Hz phase {origin}, sum {area}"
                    );
                    // Curvature contributes 1/2 tick and the air
                    // correction 9/16 tick to the low-frequency delay.
                    let exact =
                        origin as f64 + ((time * 44099.).floor() + 17. / 16.) * rate / 44100.;
                    let moment = out
                        .iter()
                        .enumerate()
                        .skip(expected - support)
                        .take((rate * 0.02) as usize)
                        .map(|(i, x)| (i as f64 - exact) * x)
                        .sum::<f64>()
                        / area;
                    assert!(
                        moment.abs() < 0.06,
                        "{rate} Hz, phase {origin}, bias {moment} frames"
                    );
                    let peak = out[expected - radius..=expected + radius]
                        .iter()
                        .map(|x| x.abs())
                        .fold(0., f64::max);
                    assert!(peak > 0.15, "{rate} Hz phase {origin}, peak {peak}");
                    assert!(
                        out[expected + (rate * 0.04) as usize..]
                            .iter()
                            .all(|x| x.abs() < 0.005)
                    );
                }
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
fn doublelay_feedback_decays_after_dc_or_periodic_input() {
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
        for frame in left.as_chunks_mut::<2>().0 {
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
