//! Quiet inputs distinguish filter instability from deliberate gain.
use super::{Vst3, find, load_small};

fn alternate<const N: usize>(
    name: &str,
    rate: f64,
    first: (usize, [f32; N]),
    second: (usize, [f32; N]),
) {
    let mut p = load_small(find(name));
    let mut left = [0.; 128];
    let mut right = left;
    for render in [Vst3::process, Vst3::process_f32] {
        p.reset();
        for i in 0..1500 {
            let input = if i < 750 { 0.00125 } else { 0. };
            for ((len, params), level) in [(first, input), (second, -2. * input)] {
                let l = &mut left[..len];
                let r = &mut right[..len];
                l.fill(level);
                r.fill(0.);
                render(&mut p, rate, &params, l, r);
                assert!(l.iter().all(|v| v.abs() < 0.01), "{name} cycle {i}");
                assert!(r.iter().all(|v| v.abs() < 1e-6), "{name} idle cycle {i}");
            }
        }
    }
}

#[test]
fn repeated_holt_forecasts_cannot_pump_a_silent_channel() {
    alternate(
        "Holt",
        192000.,
        (1, [0.65, 1., 0.5, 1., 1.]),
        (67, [0.12, 1., 1., 1., 1.]),
    );
    alternate("Holt2", 192000., (1, [1.; 5]), (67, [0., 1., 1., 1., 1.]));
}

#[test]
fn switching_cutoff_does_not_feed_a_silent_state_variable_filter() {
    for name in ["Dattorro", "Suzan"] {
        alternate(name, 44100., (1, [1.; 3]), (3, [0.5, 1., 1.]));
    }
}

#[test]
fn alternating_resonance_does_not_drive_donut_on_silence() {
    let settings = |q| [0.5, 0.5, 1., 0.5, q, 0.5, 1.];
    alternate("Donut", 44100., (1, settings(1.)), (1, settings(0.)));
}

#[test]
fn suzan_keeps_its_coupled_stages_aligned_at_minimum_resonance() {
    // This pattern is a Nyquist tone. The static fully open Suzan
    // emphasizes it to 0.1053. Check the transition against that
    // reference and require the tighter bound once 2 ms have elapsed.
    let mut fx = load_small(find("Suzan"));
    for render in [Vst3::process, Vst3::process_f32] {
        fx.reset();
        for frame in 0..3000 {
            let (frequency, x) = if frame % 2 == 0 {
                (1., 0.00125)
            } else {
                (0.75, -0.0025)
            };
            let mut left = [if frame < 1500 { x } else { 0. }];
            let mut right = [0.];
            render(&mut fx, 44100., &[frequency, 0., 1.], &mut left, &mut right);
            let limit = if frame < 88 {
                0.045
            } else if frame < 2000 {
                0.01
            } else {
                1e-6
            };
            assert!(
                left[0].abs() < limit && right[0].abs() < 1e-6,
                "frame {frame} {left:?} {right:?}"
            );
        }
    }
}

#[test]
fn opposing_cutoffs_cannot_start_a_biquad_oscillation() {
    let plus = |freq| [1., freq, 0.5, 1.];
    alternate("BiquadPlus", 44100., (7, plus(1.)), (7, plus(0.)));
    let low = |freq| [0., freq, std::f32::consts::FRAC_1_SQRT_2, 0., 1.];
    alternate("BiquadNonLin", 44100., (1, low(1.)), (1, low(0.)));
    alternate("BiquadHiLo", 44100., (3, [0., 1.]), (1, [0., 0.01]));
}

#[test]
fn nonlinear_filter_interpolates_the_sign_of_its_last_tap() {
    let mode = |kind| [kind, 0.5, 0., 0., 1.];
    alternate("BiquadNonLin", 44100., (1, mode(1.)), (67, mode(0.)));
}

#[test]
fn changing_tone_during_playback_does_not_overdrive_either_delay_head() {
    for (name, fifth) in [("TapeDelay2", 0.), ("PitchDelay", 0.5)] {
        let tone = |freq| [1., 0., freq, 0., fifth, 1.];
        alternate(name, 44100., (4, tone(0.96)), (32, tone(0.001)));
    }
}

#[test]
fn spreading_zregion2_bands_after_input_stops_limits_the_tail_peak() {
    let mut p = load_small(find("ZRegion2"));
    let settings = |first| [0.1, first, 1., 1., 1.];
    for render in [Vst3::process, Vst3::process_f32] {
        p.reset();
        let mut l = std::array::from_fn::<_, 1024, _>(|i| 0.00125 * (i as f64 * 0.371).sin());
        let mut r = [0.; 1024];
        r[1023] = 0.00125;
        render(&mut p, 44100., &settings(0.5), &mut l, &mut r);
        assert!(l.iter().any(|x| x.abs() > 0.01));
        for i in 0..21 {
            let n = if i == 0 { 512 } else { 1024 };
            l.fill(0.);
            r.fill(0.);
            render(&mut p, 44100., &settings(0.), &mut l[..n], &mut r[..n]);
            assert!(l.iter().chain(&r).all(|x| x.abs() < 0.06), "block {i}");
        }
    }
}

#[test]
fn zregion2_gain_cannot_amplify_the_silence_guard() {
    let mut p = load_small(find("ZRegion2"));
    for render in [Vst3::process, Vst3::process_f32] {
        p.reset();
        for _ in 0..16 {
            let mut l = [0.; 1024];
            let mut r = l;
            render(&mut p, 44100., &[0.1, 0., 1., 1., 1.], &mut l, &mut r);
            assert!(l.iter().chain(&r).all(|x| x.abs() < 1e-6));
        }
    }
}

#[test]
fn moving_the_y_filters_cannot_excite_the_unconnected_channel() {
    let settings = |freq| [0.1, freq, 1., 0.1, 1., 1.];
    for name in [
        "YLowpass",
        "YHighpass",
        "YBandpass",
        "YNotch",
        "YNotLowpass",
        "YNotHighpass",
        "YNotBandpass",
        "YNotNotch",
    ] {
        alternate(name, 44_100., (67, settings(1.)), (5, settings(0.)));
    }
}

// Both inputs stay silent. Some cabinet models combine their two
// channels, so left input can reach the right output.
fn quiet_alternation(name: &str, rate: f64, first: (usize, &[f32]), second: (usize, &[f32])) {
    let mut p = load_small(find(name));
    let mut l = [0.; 384];
    let mut r = l;
    for render in [Vst3::process, Vst3::process_f32] {
        p.reset();
        for i in 0..512 {
            for (len, params) in [first, second] {
                let l = &mut l[..len];
                let r = &mut r[..len];
                l.fill(0.);
                r.fill(0.);
                render(&mut p, rate, params, l, r);
                assert!(
                    l.iter().chain(r.iter()).all(|x| x.abs() < 0.0001),
                    "{name} cycle {i}"
                );
            }
        }
    }
}

#[test]
fn direct_filters_stay_quiet_during_model_and_cutoff_changes() {
    quiet_alternation("SlewSonic", 44_100., (1, &[0., 1.]), (1, &[1., 1.]));
    quiet_alternation("SlewSonic", 192_000., (3, &[0., 1.]), (3, &[1., 1.]));
    quiet_alternation(
        "Channel9",
        48_000.,
        (2, &[0.75, 0., 1.]),
        (7, &[0.5, 0., 1.]),
    );
    quiet_alternation(
        "Channel9",
        96_000.,
        (1, &[0.75, 0., 1.]),
        (1, &[0., 0., 1.]),
    );
}

#[test]
fn moving_driven_bands_cannot_feed_a_silent_channel() {
    for (name, len) in [("BiquadStack", 3), ("Parametric", 10)] {
        let mut low = [1.; 10];
        low[0] = 0.25;
        let mut high = low;
        high[0] = 0.875;
        // Unequal lengths catch moving to the block target before a ramp.
        for (a, b) in [(1, 1), (3, 3), (2, 7)] {
            quiet_alternation(name, 96_000., (a, &low[..len]), (b, &high[..len]));
        }
    }
    for name in ["ConsoleXBuss", "ConsoleXChannel", "ConsoleXPre"] {
        let mut low = [1.; 37];
        low[31] = 0.;
        quiet_alternation(name, 48_000., (32, &low), (32, &[1.; 37]));
    }
    quiet_alternation("Exciter", 96_000., (1, &[0., 1.]), (1, &[1., 1.]));
}

#[test]
fn moving_driven_bands_follow_each_effects_ramp() {
    // Both effects ramp the normalized controls before retuning their
    // driven poles. Check the first three frames after a move against
    // the independent C++ render at the Console X design rate.
    for (name, expected) in [
        (
            "BiquadStack",
            [-0.062_481_983, -0.062_474_921, -0.062_466_501],
        ),
        (
            "Parametric",
            [-0.033_467_073, -0.026_947_595, -0.021_499_288],
        ),
    ] {
        let d = find(name);
        let mut p = load_small(d);
        for render in [Vst3::process, Vst3::process_f32] {
            p.reset();
            let mut c = [0.5; 10];
            c[9] = 1.;
            let settings = &mut c[..d.params.len()];
            settings[..3].copy_from_slice(&[0.25, 0.875, 1.]);
            let mut l = [0.25, -0.125, 0.25, -0.125, 0.25, -0.125, 0.25];
            render(&mut p, 96_000., settings, &mut l, &mut [0.; 7]);
            settings[..3].copy_from_slice(&[0.875, 0.25, 0.375]);
            let mut l = [-0.0625; 3];
            render(&mut p, 96_000., settings, &mut l, &mut [0.; 3]);
            for (actual, target) in l.into_iter().zip(expected) {
                assert!(
                    (actual - target).abs() < 1e-7,
                    "{name} got {actual}, expected {target}"
                );
            }
        }
    }
}

#[test]
fn resonator_changes_do_not_amplify_the_silence_guard() {
    let mut high = [1.; 9];
    high[1] = 0.;
    quiet_alternation("MidBump", 48_000., (3, &high), (3, &[1.; 9]));
    // Let the ConsoleR control clock turn over between the two values.
    for name in ["ConsoleR", "ConsoleRMono"] {
        let defaults: Vec<_> = find(name).params.iter().map(|v| v.default).collect();
        for (index, a, b) in [(11, 192, 128), (14, 384, 64)] {
            let mut low = defaults.clone();
            low[0] = 0.5;
            low[1] = 0.;
            low[index - 1..=index + 1].copy_from_slice(&[1., 0., 1.]);
            let mut high = low.clone();
            high[index] = 1.;
            quiet_alternation(name, 48_000., (a, &low), (b, &high));
        }
    }
}

#[test]
fn mid_bump_retuning_preserves_a_bounded_filter_tail() {
    let mut p = load_small(find("MidBump"));
    for render in [Vst3::process, Vst3::process_f32] {
        for band in [0, 3, 6] {
            p.reset();
            let mut controls = [0., 0.5, 0.5, 0., 0.5, 0.5, 0., 0.5, 0.5];
            controls[band..band + 3].copy_from_slice(&[1., 1., 0.]);
            let mut l = [0.00125; 256];
            let mut r = [0.; 256];
            render(&mut p, 48_000., &controls, &mut l, &mut r);
            controls[band..band + 3].copy_from_slice(&[1., 0., 1.]);
            let mut peak = 0_f64;
            for _ in 0..8 {
                l.fill(0.);
                r.fill(0.);
                render(&mut p, 48_000., &controls, &mut l, &mut r);
                assert!(r.iter().all(|x| x.abs() < 1e-5));
                for sample in l {
                    assert!(sample.is_finite());
                    peak = peak.max(sample.abs());
                }
            }
            assert!((0.0001..0.01).contains(&peak), "band {band}, peak {peak}");
        }
    }
}

#[test]
fn console_x_cuts_do_not_pump_silent_audio() {
    for name in ["ConsoleXPre", "ConsoleXChannel"] {
        let defaults: Vec<_> = find(name).params.iter().map(|v| v.default).collect();
        // Zero bypasses the cut, so use the bottom of the active range.
        for (index, rate, a, n, b, m) in [
            (0, 96_000., 0.01, 384, 1., 56),
            (1, 44_100., 1., 4, 0.01, 24),
        ] {
            let mut first = defaults.clone();
            let mut second = defaults.clone();
            first[index] = a;
            second[index] = b;
            quiet_alternation(name, rate, (n, &first), (m, &second));
        }
    }
}

#[test]
fn mid_bump_retunes_the_smoothing_taps_after_the_poles_stop() {
    let mut p = load_small(find("MidBump"));
    for render in [Vst3::process, Vst3::process_f32] {
        p.reset();
        let mut controls = [0., 0.5, 0.5, 1., 1., 0., 0., 0.5, 0.5];
        // [1, f + q - 2, 1 - q] cancels both resonator delays.
        let mut l = [0.000625, -0.00103489375, 0.000468125];
        let mut r = l;
        render(&mut p, 48_000., &controls, &mut l, &mut r);
        controls[4..6].copy_from_slice(&[0., 1.]);
        let mut l = [0.; 32];
        let mut r = l;
        render(&mut p, 48_000., &controls, &mut l, &mut r);
        let peak = l.into_iter().map(f64::abs).fold(0., f64::max);
        assert!((0.00003..0.00006).contains(&peak), "{peak}");
    }
}

#[test]
fn console_r_normalizes_gain_at_the_current_frequency_and_q() {
    for name in ["ConsoleR", "ConsoleRMono"] {
        let mut p = load_small(find(name));
        let mut defaults: Vec<_> = find(name).params.iter().map(|v| v.default).collect();
        defaults[0] = 0.5;
        defaults[1] = 0.;
        for render in [Vst3::process, Vst3::process_f32] {
            // Start from silence to isolate the gain on new input. In
            // the low band, measure only the filter tail.
            for (index, n, omega, low, high) in [
                (7, 1024, 1.9, 0.002, 0.005),
                (10, 1024, 0.23, 0.008, 0.012),
                (13, 256, 0., 0.0005, 0.002),
            ] {
                p.reset();
                let mut controls = defaults.clone();
                controls[index..index + 3].copy_from_slice(&[1., 1., 0.]);
                let mut left = [0.; 1024];
                if omega == 0. {
                    left[..n].fill(0.00125);
                }
                let mut right = left;
                render(&mut p, 48_000., &controls, &mut left[..n], &mut right[..n]);
                controls[index..index + 3].copy_from_slice(&[1., 0., 1.]);
                for (i, sample) in left.iter_mut().enumerate() {
                    *sample = if omega == 0. {
                        0.
                    } else {
                        0.00125 * ((i + n) as f64 * omega).cos()
                    };
                }
                right = left;
                render(&mut p, 48_000., &controls, &mut left, &mut right);
                for lane in [&left, &right] {
                    assert!(lane.iter().all(|x| x.is_finite()));
                    let peak = lane.iter().copied().map(f64::abs).fold(0., f64::max);
                    assert!(
                        (low..high).contains(&peak),
                        "{name} control {index}, peak {peak}"
                    );
                }
            }
        }
    }
}

#[test]
fn changing_mute_with_bright_off_preserves_slew_sonic_filter_history() {
    let d = find("SlewSonic");
    let mut p = load_small(d);
    for rate in [44100., 48000., 96000., 192000.] {
        let delay = d.latency_at(rate) as usize;
        for render in [Vst3::process, Vst3::process_f32] {
            for bright in [0.25, 0.5, 1.] {
                let mut resume = |mute| {
                    p.reset();
                    let on = [0., bright];
                    // Drive at least one design frame even at double rate.
                    let n = (rate / 96000.).ceil() as usize;
                    render(&mut p, rate, &on, &mut [0.01; 2][..n], &mut [-0.02; 2][..n]);
                    render(&mut p, rate, &[mute, 0.], &mut [0.], &mut [0.]);
                    let mut left = vec![0.; delay + 128];
                    let mut right = left.clone();
                    render(&mut p, rate, &on, &mut left, &mut right);
                    [left, right]
                };
                let original = resume(0.);
                let peak = original[0][delay..]
                    .iter()
                    .copied()
                    .map(f64::abs)
                    .fold(0., f64::max);
                assert!(peak > 1e-4, "rate={rate}, bright={bright}, peak={peak}");
                assert_eq!(original, resume(1.));
            }
        }
    }
}

#[test]
fn moving_cutoff_and_high_gain_do_not_start_z2_on_silence() {
    for name in ["ZLowpass2", "ZHighpass2", "ZBandpass2", "ZNotch2"] {
        let tone = |freq| [0.1, freq, 1., 0.5];
        quiet_alternation(name, 44_100., (1, &tone(1.)), (1, &tone(0.)));
        quiet_alternation(name, 44_100., (3, &tone(1.)), (1, &tone(0.01)));
        quiet_alternation(
            name,
            44_100.,
            (67, &[1., 0.5, 1., 0.5]),
            (5, &[0., 0.5, 1., 0.5]),
        );
    }
}

#[test]
fn alternating_tone_cannot_drive_an_idle_amp_cabinet() {
    for name in [
        "BigAmp", "FireAmp", "GrindAmp", "LeadAmp", "LilAmp", "MidAmp",
    ] {
        let tone = |freq| [0.5, freq, 0.8, 1.];
        quiet_alternation(name, 44_100., (7, &tone(1.)), (7, &tone(0.)));
        quiet_alternation(name, 44_100., (67, &tone(1.)), (5, &tone(0.)));
        quiet_alternation(name, 44_100., (11, &tone(0.7)), (1, &tone(0.25)));
    }
    quiet_alternation("CrickBass", 44_100., (7, &[0.5, 1.]), (7, &[0.5, 0.]));
}

#[test]
fn opening_the_power_stage_after_quiet_input_is_independent_of_block_splits() {
    for name in ["FireAmp", "LeadAmp"] {
        let mut p = load_small(find(name));
        for render in [Vst3::process, Vst3::process_f32] {
            for rate in [44_100., 48_000., 88_200., 96_000., 132_300., 192_000.] {
                let mut tail = |blocks: &[usize]| {
                    p.reset();
                    let mut l =
                        std::array::from_fn::<_, 1024, _>(|i| 0.00125 * (i as f64 * 0.371).sin());
                    let mut r = [0.; 1024];
                    r[1023] = 0.00125;
                    render(&mut p, rate, &[1., 0., 1., 1.], &mut l, &mut r);
                    l.fill(0.);
                    r.fill(0.);
                    let mut from = 0;
                    for &size in blocks {
                        let end = from + size;
                        render(&mut p, rate, &[1.; 4], &mut l[from..end], &mut r[from..end]);
                        from = end;
                    }
                    assert_eq!(from, l.len());
                    let peak = l.iter().chain(&r).fold(0.0_f64, |m, v| m.max(v.abs()));
                    assert!(peak < 0.1, "{name} at {rate}: {peak}");
                    [l, r]
                };
                let one = tail(&[1024]);
                let split = tail(&[1, 7, 31, 119, 512, 354]);
                assert!(one == split, "{name} at {rate}");
            }
        }
    }
}

// Move one control while every other parameter stays at its default.
fn sweep_on_silence(name: &str, rate: f64, axis: usize, open: (usize, f32), shut: (usize, f32)) {
    let mut high: Vec<_> = find(name).params.iter().map(|p| p.default).collect();
    let mut low = high.clone();
    high[axis] = open.1;
    low[axis] = shut.1;
    quiet_alternation(name, rate, (open.0, &high), (shut.0, &low));
}

#[test]
fn idle_distortion_and_isolator_stay_quiet_across_cutoff_changes() {
    for name in ["Dirt", "Edge"] {
        sweep_on_silence(name, 44_100., 1, (67, 1.), (5, 0.));
    }
    sweep_on_silence("Isolator", 192_000., 0, (1, 1.), (1, 0.));
}

#[test]
fn moving_the_tank_filters_on_silence_cannot_start_a_return() {
    sweep_on_silence("Infinity", 44_100., 0, (1, 1.), (67, 0.));
    sweep_on_silence("Infinity2", 44_100., 0, (1, 1.), (67, 0.1));
    sweep_on_silence("MatrixVerb", 192_000., 0, (4, 0.96), (32, 0.001));
}

#[test]
fn spreading_region_bands_cannot_amplify_silence() {
    sweep_on_silence("XRegion", 192_000., 1, (1, 1.), (11, 0.1));
    sweep_on_silence("ZRegion", 44_100., 1, (4, 0.96), (32, 0.001));
}

#[test]
fn changing_the_high_pass_ceiling_does_not_start_an_oscillation() {
    alternate(
        "XHighpass",
        44_100.,
        (1, [0.5, 1., 1., 1.]),
        (3, [0.5, 1., 0., 1.]),
    );
    alternate(
        "XHighpass",
        44_100.,
        (1, [0.5, 1., 0.99999, 1.]),
        (3, [0.5, 1., 0., 1.]),
    );
}

#[test]
fn full_input_gain_in_z_filters_does_not_amplify_silence() {
    for name in ["ZLowpass", "ZNotch", "ZHighpass", "ZBandpass"] {
        quiet_alternation(
            name,
            44_100.,
            (67, &[1., 0.5, 1., 0.5]),
            (5, &[0., 0.5, 1., 0.5]),
        );
        quiet_alternation(
            name,
            44_100.,
            (67, &[1., 0.95, 1., 1.]),
            (5, &[0., 0.95, 1., 1.]),
        );
    }
}

fn quiet_patch(name: &str, rate: f64, settings: &[f32]) {
    let mut p = load_small(find(name));
    for render in [Vst3::process, Vst3::process_f32] {
        p.reset();
        for block in 0..8 {
            let mut left = [0.; 1024];
            let mut right = left;
            render(&mut p, rate, settings, &mut left, &mut right);
            for x in left.into_iter().chain(right) {
                assert!(
                    x.abs() < 1e-7,
                    "{name} at {rate} Hz, block {block}, sample {x}"
                );
            }
        }
    }
}

#[test]
fn chimey_bands_do_not_multiply_silence_through_the_stack() {
    quiet_patch(
        "ChimeyGuitar",
        192_000.,
        &[1., 1., 1., 1., 0., 1., 1., 0., 0., 1.],
    );
    quiet_patch(
        "ChimeyDeluxe",
        192_000.,
        &[1., 1., 1., 1., 1., 1., 1., 0., 1., 1.],
    );
}

#[test]
fn tape_delay_feedback_needs_an_input_signal() {
    for balance in [0., 0.5, 1.] {
        quiet_patch("TapeDelay", 44_100., &[0., 1., 0., 1., balance, 1.]);
    }
    // At zero delay and neutral tone a real input should still repeat.
    let mut p = load_small(find("TapeDelay"));
    let mut left = [0.25, 0., 0.];
    let mut right = [0.; 3];
    p.process(44_100., &[0., 1., 0., 0.5, 0.5, 0.], &mut left, &mut right);
    assert_eq!(left, [0.25, 0.25 * 0.65, 0.25 * 0.65 * 0.65]);
    assert_eq!(right, [0.; 3]);
}

#[test]
fn tape_fat_and_delay_give_the_first_impulse_all_three_taps() {
    // TapeFat divides by the number of delays. TapeDelay includes
    // the current input in its divisor to keep the feedback stable.
    let fat = f64::from((1 << 22) / 3) / 8_388_608.;
    for (name, settings, tap) in [
        ("TapeFat", &[1., 0.][..], fat),
        ("TapeDelay", &[0., 1., 0., 0., 1., 0.], 0.125),
    ] {
        let mut p = load_small(find(name));
        let mut l = [0.; 260];
        let mut r = l;
        for n in [0, 128, 256] {
            l[n] = 0.5;
            r[n] = -0.5;
        }
        p.process(44_100., settings, &mut l, &mut r);
        for (i, (x, y)) in l.into_iter().zip(r).enumerate() {
            let value = if i % 128 < 4 { tap } else { 0. };
            assert_eq!([x, y], [value, -value], "{name} at {i}");
        }
    }
}

#[test]
fn weight_cannot_turn_silence_into_a_tone_when_frequency_moves() {
    let mut p = load_small(find("Weight"));
    for render in [Vst3::process, Vst3::process_f32] {
        p.reset();
        for cycle in 0..120 {
            for (freq, frames) in [(1., 60), (0., 400)] {
                let mut l = [0.; 400];
                let mut r = l;
                if cycle == 0 && frames == 60 {
                    l[0] = 0.125;
                }
                render(
                    &mut p,
                    44100.,
                    &[freq, 1.],
                    &mut l[..frames],
                    &mut r[..frames],
                );
                let limit = if cycle < 60 { 0.126 } else { 1e-6 };
                assert!(
                    l[..frames].iter().all(|x| x.abs() < limit),
                    "impulse cycle {cycle}"
                );
                assert!(
                    r[..frames].iter().all(|x| x.abs() < 1e-6),
                    "silence cycle {cycle}"
                );
            }
        }
    }
}

#[test]
fn high_gain_amps_and_output_stages_keep_the_input_guard_quiet() {
    let mut channel = [1.0; 18];
    channel[15] = 0.0; // Hipass off
    channel[16] = 0.5; // Centered pan
    let mut pre = [1.0; 17];
    pre[15] = 0.0;
    // Send silence to both channels. Some cabinets intentionally crossfeed.
    for (name, settings) in [
        ("Density", &[1.0, 0.01, 1.0, 1.0][..]),
        ("Density2", &[1.0, 0.01, 1.0, 1.0]),
        ("Edge", &[1.0, 1.0, 0.01, 1.0, 1.0]),
        ("MultiBandDistortion", &[1.0; 9]),
        ("XNotch", &[1.0; 4]),
        ("ConsoleX2Channel", &channel),
        ("ConsoleX2Pre", &pre),
        ("DubSub2", &[1.0, 0.01, 1.0]),
        ("BigAmp", &[1.0, 0.375, 1.0, 1.0]),
        ("FireAmp", &[1.0, 1.0, 1.0, 1.0]),
        ("GrindAmp", &[1.0, 0.0, 1.0, 1.0]),
        ("LeadAmp", &[1.0, 1.0, 1.0, 1.0]),
        ("LilAmp", &[1.0, 1.0, 1.0, 1.0]),
        ("MidAmp", &[1.0, 1.0, 1.0, 1.0]),
        ("CrickBass", &[1.0, 0.5]),
        ("ZOutputStage", &[1.0, 1.0]),
        ("ZAcidLowpass", &[1.0, 1.0, 1.0, 0.0, 1.0, 1.0]),
    ] {
        let mut p = load_small(find(name));
        for rate in [44_100., 96_000., 192_000.] {
            for render in [Vst3::process, Vst3::process_f32] {
                p.reset();
                for _ in 0..4 {
                    let mut l = [0.; 1024];
                    let mut r = l;
                    render(&mut p, rate, settings, &mut l, &mut r);
                    for sample in l.into_iter().chain(r) {
                        assert!(
                            sample.abs() < 1e-7,
                            "{name} at {rate} Hz generated {sample}"
                        );
                    }
                }
                let mut l = [0.; 1024];
                let mut r = l;
                l[..32].fill(0.25);
                render(&mut p, rate, settings, &mut l, &mut r);
                assert!(
                    l.iter().any(|x| x.abs() > 1e-4),
                    "{name} suppressed the test signal at {rate} Hz"
                );
            }
        }
    }
}
