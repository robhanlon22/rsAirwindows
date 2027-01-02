//! Boundary impulses and fixed-control renders exercise delay history and timing.
use super::{find, load, load_small, render_in_blocks};
use airwindows_dsp::{noise, quantize};
use airwindows_host::Vst3;

#[test]
fn bright_ambience_returns_all_seventeen_short_reflections() {
    for single in [false, true] {
        let mut left = vec![0.; 17_000];
        let mut right = left.clone();
        let starts = [0, 12_681, 16_384];
        for start in starts {
            left[start] = 1.;
            right[start] = -0.5;
        }
        render_in_blocks(
            find("BrightAmbience"),
            &[1., 0., 0.],
            single,
            96000.,
            127,
            &mut left,
            &mut right,
        );
        for start in starts {
            let mut count = 0;
            for frame in start..=start + 313 {
                if left[frame].abs() > 1e-6 {
                    count += 1;
                    assert!((left[frame] - 0.25).abs() < 1e-6);
                    assert!((right[frame] + 0.125).abs() < 1e-6);
                }
            }
            assert_eq!(count, 17, "impulse at {start}");
        }
    }
}

#[test]
fn a_clipped_attack_drives_enhancement_at_every_write_position() {
    for single in [false, true] {
        let mut left = vec![0.; 12_000];
        let mut right = left.clone();
        for start in [0, 8192, 11_021] {
            left[start] = 1.;
        }
        render_in_blocks(
            find("ADClip7"),
            &[0.5, 1., 1., 1.],
            single,
            44100.,
            31,
            &mut left,
            &mut right,
        );
        for start in [0, 8192, 11_021] {
            assert!(
                left[start + 1] < -0.001,
                "no treble from impulse at {start}"
            );
            assert!(right[start + 1].abs() < 1e-6);
        }
    }
}

#[test]
fn adclip7_releases_bass_when_enhance_closes() {
    for render in [Vst3::process, Vst3::process_f32] {
        for rate in [44_100., 192_000.] {
            for enhance in [0., 0.00001] {
                let mut p = load_small(find("ADClip7"));
                // Turn down Enhance immediately after the first bass tap
                // has reached every phase of the design period.
                let spacing = (rate / 44_100_f64).ceil() as usize;
                let mut remaining = (613. * rate / 44_100.).ceil() as usize + spacing;
                let mut first = true;
                while remaining > 0 {
                    let n = remaining.min(1024);
                    let mut left = [0.; 1024];
                    if first {
                        left[..spacing].fill(2.);
                        first = false;
                    }
                    render(
                        &mut p,
                        rate,
                        &[0., 1., 1., 1.],
                        &mut left[..n],
                        &mut [0.; 1024][..n],
                    );
                    remaining -= n;
                }
                let mut left = [0.; 1024];
                let mut right = [0.; 1024];
                for block in 0..(8 * spacing) {
                    left.fill(0.);
                    right.fill(0.);
                    render(&mut p, rate, &[0., 1., enhance, 1.], &mut left, &mut right);
                    if block == 0 {
                        let lowest = left[..spacing].iter().copied().fold(0., f64::min);
                        assert!(lowest < -0.00009, "the tail should fade, got {lowest}");
                    }
                    assert!(right.iter().all(|x| x.abs() < 1e-6));
                }
                assert!(
                    left.iter().all(|x| x.abs() < 1e-6),
                    "{rate}, Enhance {enhance}, Clips {}",
                    left[1023]
                );
                left.fill(0.);
                right.fill(0.);
                render(&mut p, rate, &[0., 1., 1., 0.], &mut left, &mut right);
                assert!(
                    left.iter().all(|x| x.abs() < 1e-6),
                    "{rate}, Enhance {enhance}, Normal {}",
                    left[0]
                );
            }
        }
    }
}

#[test]
fn boost_cannot_poison_the_adclip7_enhancement_filters() {
    for single in [false, true] {
        let mut left = vec![0.; 8192];
        let mut right = left.clone();
        left[1] = f64::from(f32::MAX);
        right[2] = -f64::from(f32::MAX);
        render_in_blocks(
            find("ADClip7"),
            &[1., 1., 1., 1.],
            single,
            44100.,
            37,
            &mut left,
            &mut right,
        );
        for (i, (l, r)) in left.iter().zip(right).enumerate() {
            assert!(l.abs() <= 1. && r.abs() <= 1., "frame {i} {l} {r}");
        }
    }
}

#[test]
fn colored_dither_uses_distinct_whole_draws_at_fixed_physical_ages() {
    // Three exact common periods at each laboratory rate. Vary the pull
    // size so resetting the fractional origin at a call would fail.
    for rate in [44100usize, 48000, 88200, 96000, 176400, 192000] {
        let period = 441;
        for lag in [1usize, 4, 100] {
            let frames = period * 6;
            let signal = 0.25;
            let mut left = vec![signal; frames];
            let mut right = left.clone();
            render_in_blocks(
                find("NodeDither"),
                &[lag as f32 / 100., 0.],
                false,
                rate as f64,
                103,
                &mut left,
                &mut right,
            );
            let mut seeds = noise::Stereo::default();
            let mut draws = Vec::new();
            let mut sum = 0;
            for (i, (l, r)) in left.into_iter().zip(right).enumerate() {
                let age = (lag * rate + ((i + 1) * rate) % 44100) / 44100;
                sum += age;
                let current = [seeds.left, seeds.right].map(|x| f64::from(x) / noise::UINT_MAX);
                let delayed = if i < age { [0.; 2] } else { draws[i - age] };
                let expected = std::array::from_fn(|ch| {
                    (signal * quantize::HD + current[ch] - delayed[ch]).floor() / quantize::HD
                });
                assert_eq!([l, r], expected, "{rate} draw {i} lag {lag}");
                draws.push(current);
                seeds.advance();
            }
            assert_eq!(sum * 44100, lag * rate * frames);
        }
    }
}

#[test]
fn node_dither_subtracts_the_draw_from_the_requested_frame() {
    let signal = 0.25;
    let mut left = vec![signal; 5000];
    let mut right = left.clone();
    // Maximum Node at 44.1 kHz delays exactly 100 samples.
    render_in_blocks(
        find("NodeDither"),
        &[1., 0.],
        false,
        44100.,
        103,
        &mut left,
        &mut right,
    );
    let mut seeds = noise::Stereo::default();
    let mut draws = Vec::new();
    for (i, (l, r)) in left.into_iter().zip(right).enumerate() {
        let current = [seeds.left, seeds.right].map(|seed| f64::from(seed) / noise::UINT_MAX);
        let delayed = if i < 100 { [0.; 2] } else { draws[i - 100] };
        let expected = std::array::from_fn(|ch| {
            (signal * quantize::HD + current[ch] - delayed[ch]).floor() / quantize::HD
        });
        assert_eq!([l, r], expected, "draw at {i}");
        draws.push(current);
        seeds.advance();
    }
}

#[test]
fn hull_keeps_the_oldest_sample_of_the_longest_average() {
    // Use opposite inputs so the shared denormal guard cancels in the difference.
    for single in [false, true] {
        let mut left = vec![0.; 2045];
        let mut right = left.clone();
        left[0] = 1.;
        right[0] = -1.;
        render_in_blocks(
            find("Hull"),
            &[1., 0.],
            single,
            96000.,
            64,
            &mut left,
            &mut right,
        );
        let first = (2. / 1001. - 1. / 2001.) / 45.;
        let last = -1. / (2001. * 45.);
        for (frame, expected) in [(0, first), (2044, last)] {
            let signal = (left[frame] - right[frame]) * 0.5;
            assert!((signal - expected).abs() < 1e-8, "{frame} got {signal}");
        }
    }
}

#[test]
fn star_child_preserves_an_attack_on_startup_and_wrap() {
    for desc in [find("StarChild"), find("StarChild2")] {
        for single in [false, true] {
            for at in [0, 22_051, 32_768] {
                let mut left = vec![0.; at + 16_000];
                let mut right = left.clone();
                left[at] = 1.;
                render_in_blocks(
                    desc,
                    &[1., 0., 1.],
                    single,
                    44100.,
                    127,
                    &mut left,
                    &mut right,
                );
                for samples in [&left, &right] {
                    assert!(
                        samples[at..].iter().any(|x| x.abs() > 0.25),
                        "{} at {at}",
                        desc.name
                    );
                }
            }
        }
    }
}

#[test]
fn star_child_does_not_restart_the_pitch_sweep_at_each_block() {
    for desc in [find("StarChild"), find("StarChild2")] {
        for single in [false, true] {
            for rate in [44_100., 132_300.] {
                let process = |block| {
                    let mut l = (0..8_192)
                        .map(|i| (f64::from(i) * 0.13).sin() * 0.25)
                        .collect::<Vec<_>>();
                    let mut r = vec![0.; l.len()];
                    render_in_blocks(
                        desc,
                        &[0.125, 0.25, 1.],
                        single,
                        rate,
                        block,
                        &mut l,
                        &mut r,
                    );
                    l.into_iter().zip(r)
                };
                let first = process(1024).zip(process(31)).position(|(a, b)| a != b);
                assert_eq!(first, None, "{} {rate} single={single}", desc.name);
            }
        }
    }
}

#[test]
fn golem_uses_the_correct_microphone_after_crossing_or_leaving_zero() {
    for (phase, frames) in [(0., 30), (0.45, 700)] {
        for (from, to, expected) in [
            (0., 1., 0.125),
            (1., 0., -0.0625),
            (0.5, 1., 0.125),
            (0.5, 0., -0.0625),
        ] {
            let mut fx = load(find("Golem"));
            let mut l = vec![0.25; frames];
            let mut r = vec![-0.125; frames];
            fx.process(44_100., &[0.5, from, phase], &mut l, &mut r);
            l.fill(0.);
            r.fill(0.);
            fx.process(44_100., &[0.5, to, phase], &mut l, &mut r);
            // In the first two milliseconds the old endpoint is still
            // audible. Both heads must read the correct microphone.
            let old = if from == 0. {
                -0.0625
            } else if from == 1. {
                0.125
            } else {
                0.
            };
            for (i, sample) in l.into_iter().chain(r).enumerate() {
                let t = ((i % frames + 1) as f64 * 500. / 44100.).min(1.);
                let target = old * (1. - t) + expected * t;
                assert!(
                    (sample - target).abs() < 1e-7,
                    "{from} to {to} gave {sample}, expected {target}"
                );
            }
        }
    }
}

#[test]
fn golem_reverses_mode_and_balance_without_rewriting_the_recording() {
    for rate in [44100., 48000., 96000., 192000.] {
        for process in [
            airwindows_host::Vst3::process,
            airwindows_host::Vst3::process_f32,
        ] {
            let mut fx = load(find("Golem"));
            let mut last = 0.25;
            // Record the left microphone even while its gain is zero.
            // Arm the long offset, reverse polarity mid-fade, then
            // settle with the right microphone completely muted.
            for (count, params) in [
                (1024, [1., 1., 0.45]),
                (1024, [1., 1., 0.45]),
                (1024, [1., 1., 0.45]),
                (17, [0., 1., 0.2]),
                (11, [0., 1., 0.45]),
                (512, [0., 1., 0.6]),
            ] {
                let mut l = vec![0.5; count];
                let mut r = vec![0.25; count];
                process(&mut fx, rate, &params, &mut l, &mut r);
                for (x, y) in l.into_iter().zip(r) {
                    assert!((x - y).abs() < 1e-6);
                    assert!(
                        (x - last).abs() < 1.8 / (rate * 0.002),
                        "{rate} Hz, {x} from {last}"
                    );
                    last = x;
                }
            }
            assert!((last + 0.5).abs() < 1e-6, "{rate} Hz, {last}");
        }
    }
}

#[test]
fn equal_width_and_center_still_record_the_side_signal() {
    // Changing Center glides from zero to the final side delay.
    // With constant anti-phase input no point of that glide should
    // encounter a missing sample in the recording, even on frame one.
    let start = |center| {
        let mut fx = load(find("Wider"));
        fx.process(
            44_100.,
            &[1., center, 1.],
            &mut [0.125; 64],
            &mut [-0.125; 64],
        );
        let mut l = [0.125; 192];
        let mut r = [-0.125; 192];
        l[128..].fill(0.);
        r[128..].fill(0.);
        fx.process(44_100., &[1., 0., 1.], &mut l, &mut r);
        [l, r]
    };
    let steady = start(0.);
    assert!(steady[0][128] > 0.1);
    for (a, b) in start(1.)
        .into_iter()
        .flatten()
        .zip(steady.into_iter().flatten())
    {
        assert!((a - b).abs() < 1e-15, "{a} vs {b}");
    }
}

#[test]
fn chorus_ensemble_has_no_full_buffer_echo_at_short_ranges() {
    for range in [0., 0.04] {
        let mut l = vec![0.; 8200];
        let mut r = l.clone();
        l[0] = 0.25;
        r[0] = -0.125;
        render_in_blocks(
            find("ChorusEnsemble"),
            &[0., range, 1.],
            false,
            44_100.,
            127,
            &mut l,
            &mut r,
        );
        assert!(l[..8].iter().any(|x| x.abs() > 0.1));
        let echo = l[8170..]
            .iter()
            .chain(&r[8170..])
            .map(|x| x.abs())
            .fold(0., f64::max);
        assert!(
            echo < 0.001,
            "Range {range} returned {echo} after 8,175 frames"
        );
    }
}

#[test]
fn lengthening_delays_after_silence_does_not_replay_stale_samples() {
    // Disable regeneration. The remaining delay times are shorter
    // than the silent interval, even with a full buffer.
    for (desc, active, index, short) in [
        (find("StereoEnsemble"), &[1., 1.][..], 0, 0.),
        (find("BezEQ2"), &[0.5, 0.005, 0.5, 1., 0.5], 1, 1.),
        (find("BezEQ2"), &[0.5, 1., 0.5, 0.075, 0.5], 3, 1.),
        (find("Disintegrate"), &[1., 1., 1., 0.77, 1.], 2, 0.),
        (
            find("TakeCare"),
            &[0.15, 0.5, 0.5, 0., 0.5, 1., 1., 1.],
            5,
            0.,
        ),
    ] {
        let render_tail = |peak: f64| {
            let mut effect = load(desc);
            let mut l = [0.; 1024];
            let mut r = l;
            for block in 0..8 {
                for i in 0..l.len() {
                    let t = std::f64::consts::TAU * ((block * 1024 + i) as f64) / 44_100.;
                    l[i] = peak * (997. * t).cos();
                    r[i] = -peak * (251. * t).sin();
                }
                effect.process(44_100., active, &mut l, &mut r);
            }
            let mut quiet = active.to_vec();
            quiet[index] = short;
            let mut output = Vec::new();
            for block in 0..100 {
                l.fill(0.);
                r.fill(0.);
                let params = if block < 64 { &quiet[..] } else { active };
                effect.process(44_100., params, &mut l, &mut r);
                if block >= 64 {
                    output.extend(l);
                    output.extend(r);
                }
            }
            output
        };
        let clean = render_tail(0.);
        let previous = render_tail(0.38);
        let peak = previous
            .iter()
            .zip(clean)
            .map(|(a, b)| (a - b).abs())
            .fold(0., f64::max);
        assert!(
            peak < 1e-6,
            "{} returned stale audio with peak {peak}",
            desc.name
        );
    }
}
// Measure the peak difference from a silent run with the same seed and
// control changes. Subtraction cancels the common noise floor and dither.
fn peak_stale_response(
    name: &str,
    rate: f64,
    params: &[f32],
    control: usize,
    prime: usize,
    silent_blocks: usize,
) -> f64 {
    let mut effect = load_small(find(name));
    let mut peak = 0.0_f64;
    for process in [Vst3::process, Vst3::process_f32] {
        let mut render = |impulse_amplitude: f64| {
            effect.reset();
            let mut controls = params.to_vec();
            let mut left = [0.0; 1024];
            let mut right = left;
            left[prime - 1] = impulse_amplitude;
            process(
                &mut effect,
                rate,
                params,
                &mut left[..prime],
                &mut right[..prime],
            );

            controls[control] = 0.0;
            for _ in 0..silent_blocks {
                left.fill(0.);
                right.fill(0.);
                process(&mut effect, rate, &controls, &mut left, &mut right);
            }
            controls[control] = 1.0;
            let mut output = Vec::with_capacity(36 * 2048);
            for _ in 0..36 {
                left.fill(0.);
                right.fill(0.);
                process(&mut effect, rate, &controls, &mut left, &mut right);
                output.extend(left);
                output.extend(right);
            }
            output
        };
        let impulse_response = render(1.0);
        for (x, y) in impulse_response.into_iter().zip(render(0.0)) {
            let delta = (x - y).abs();
            assert!(delta.is_finite(), "{name}");
            peak = peak.max(delta);
        }
    }
    peak
}

#[test]
fn opening_a_room_predelay_cannot_replay_the_first_frame() {
    for (name, controls, predelay) in [
        ("CreamCoat", &[0., 0., 1., 0., 1.][..], 3),
        ("kBeyond", &[0., 1., 1., 1., 0., 1.], 4),
        ("kCathedral4", &[0., 1., 1., 1., 0., 1.], 4),
        ("kCosmos", &[0., 1., 1., 1., 0., 1.], 4),
        ("kCathedral3", &[0.5, 0., 1., 0., 1.], 3),
        ("kGuitarHall", &[0.5, 0., 1., 0., 1.], 3),
    ] {
        let peak = peak_stale_response(name, 44_100., controls, predelay, 1, 128);
        assert!(peak < 1e-6, "{name} returned {peak} from a closed predelay");
    }
}

#[test]
fn resizing_a_room_after_silence_does_not_restore_stale_reflections() {
    for (name, controls, prime) in [
        ("Chamber", &[1., 0., 0., 0., 1.][..], 61),
        ("Verbity", &[1., 0., 0., 1.], 401),
        ("Verbity2", &[1., 0., 0., 1.], 551),
    ] {
        let peak = peak_stale_response(name, 44_100., controls, 0, prime, 64);
        assert!(peak < 1e-6, "{name} returned {peak} after a size change");
    }
}

#[test]
fn chamber2_thick_retains_the_glitch_echo() {
    // The echo returns on frame 20,884 after the control change.
    const RETURN: usize = 20_884;
    const PAUSE: usize = 64;
    // Chamber2 deliberately reopens old slots when Thick returns to zero.
    let mut room = load_small(find("Chamber2"));
    let mut left = [0.; 1024];
    let mut right = left;
    let echo = [1., 0., 0., 1.];
    left[1000] = 1.;
    room.process(44_100., &echo, &mut left, &mut right);
    left.fill(0.);
    right.fill(0.);
    room.process(44_100., &echo, &mut left[..78], &mut right[..78]);
    for block in 0..=PAUSE + RETURN / 1024 {
        left.fill(0.);
        right.fill(0.);
        let params = if block < PAUSE {
            [1., 0., 1., 1.]
        } else {
            echo
        };
        room.process(44_100., &params, &mut left, &mut right);
    }
    assert!((left[RETURN % 1024] - 1.5).abs() < 1e-6);
}

#[test]
fn ultralight_predelays_expire_stale_samples_at_minimum_length() {
    for (name, params, index, prime) in [
        ("Ultralight", &[1., 0., 1., 1., 1., 1., 0.][..], 4, 1),
        ("Ultralight2", &[0., 0., 0., 1., 1., 0.], 3, 7),
        ("Ultralight3", &[0., 0., 0., 1., 1., 0., 0., 0.], 3, 7),
    ] {
        let peak = peak_stale_response(name, 48_000., params, index, prime, 64);
        assert_eq!(peak, 0.0, "{name}");
    }
}

#[test]
fn modulated_rooms_forget_an_abandoned_predelay() {
    for (name, params, index) in [
        ("MatrixVerb", &[1., 1., 0., 0., 1., 0.5, 1.][..], 4),
        ("Reverb", &[1., 1.], 0),
    ] {
        let peak = peak_stale_response(name, 44_100., params, index, 1024, 64);
        assert!(peak < 1e-6, "{name} returned {peak}");
    }
}

#[test]
fn moving_the_listener_cannot_recall_an_abandoned_reflection() {
    for name in [
        "kCathedral5",
        "kStation",
        "kAlienSpaceship",
        "kGuitarHall2",
        "kWoodRoom",
    ] {
        let controls = [0., 0.5, 0.5, 1., 1., 1.];
        let peak = peak_stale_response(name, 44_100., &controls, 4, 480, 64);
        assert!(peak < 1e-6, "{name} returned {peak}");
    }
}

#[test]
fn disintegrate_releases_dc_when_the_output_filter_closes() {
    for filter in [1., 0.999999] {
        let mut fx = load(find("Disintegrate"));
        let mut controls = [0.5, 0.5, 0., 0.5, 1.];
        let mut l = [0.5; 512];
        let mut r = [-0.25; 512];
        fx.process(44_100., &controls, &mut l, &mut r);
        controls[3] = filter;
        for _ in 0..256 {
            l.fill(0.);
            r.fill(0.);
            fx.process(44_100., &controls, &mut l, &mut r);
        }
        let peak = l.into_iter().chain(r).map(f64::abs).fold(0., f64::max);
        assert!(peak < 1e-6, "filter {filter} held {peak}");
    }
}

#[test]
fn bez_eq2_raising_mid_cannot_amplify_queued_highs() {
    let mut effect = load_small(find("BezEQ2"));
    for process in [Vst3::process, Vst3::process_f32] {
        for rate in [44_100., 88_200., 192_000.] {
            for mid in [0., f32::MIN_POSITIVE, 0.000051, 0.001, 0.01] {
                effect.reset();
                let mut left: [f64; 1024] =
                    std::array::from_fn(|i| if i % 2 == 0 { 0.125 } else { -0.125 });
                let signal = left;
                let mut right = [0.; 1024];
                let delay = 0_u32;
                for _ in 0..1 + delay.div_ceil(1024) {
                    left = signal;
                    right = left.map(|x| -x * 0.5);
                    process(
                        &mut effect,
                        rate,
                        &[1., 0.75, mid, 0.25, 0.],
                        &mut left,
                        &mut right,
                    );
                }
                assert_eq!(effect.latency(), delay);
                // The documented Mid endpoint mutes treble. No positive
                // setting needs to divide by Mid or mute the high band.
                if mid == 0. {
                    assert!(left[900..].iter().all(|x| x.abs() < 1e-7));
                } else {
                    assert!(left[900..].iter().any(|x| x.abs() > 0.1));
                }
                left.fill(0.);
                right.fill(0.);
                process(
                    &mut effect,
                    rate,
                    &[1., 0.75, 1., 0.25, 0.],
                    &mut left,
                    &mut right,
                );
                let peak = left
                    .into_iter()
                    .chain(right)
                    .map(f64::abs)
                    .fold(0., f64::max);
                assert!(peak < 0.5, "Mid {mid} at {rate} Hz reached {peak}");
            }
        }
    }
}

#[test]
fn bez_eq2_crossing_zero_mid_fades_treble_in_both_directions() {
    let mut effect = load_small(find("BezEQ2"));
    let mut reference = load_small(find("BezEQ2"));
    for process in [Vst3::process, Vst3::process_f32] {
        for rate in [44_100., 48_000., 96_000., 192_000.] {
            effect.reset();
            reference.reset();
            let signal: [f64; 1024] =
                std::array::from_fn(|i| if i % 2 == 0 { 0.125 } else { -0.125 });
            let mut previous = 0.;
            for mid in [0., 0., f32::MIN_POSITIVE, 0.] {
                let mut left = signal;
                let mut right = signal.map(|x| -x);
                let mut high = signal;
                let mut other = right;
                process(
                    &mut reference,
                    rate,
                    &[1., 0.75, f32::MIN_POSITIVE, 0.25, 0.],
                    &mut high,
                    &mut other,
                );
                process(
                    &mut effect,
                    rate,
                    &[1., 0.75, mid, 0.25, 0.],
                    &mut left,
                    &mut right,
                );
                // Upstream's native-rate interval averaging varies the
                // high band within the repeating waveform. Measure the
                // gain edit relative to that waveform, not adjacent peaks.
                for (level, full) in left.into_iter().zip(high) {
                    if full.abs() < 0.01 {
                        continue;
                    }
                    let gain = level / full;
                    assert!((-1e-5..=1.00001).contains(&gain), "{rate} Hz, gain {gain}");
                    assert!(
                        (gain - previous).abs() < 0.06,
                        "{rate} Hz, {mid}, {previous} -> {gain}"
                    );
                    previous = gain;
                }
                if mid == 0. {
                    assert!(previous.abs() < 1e-5);
                } else {
                    assert!((previous - 1.).abs() < 1e-5);
                }
            }
        }
    }
}

#[test]
fn bez_eq2_preserves_the_first_frame_at_equal_gains() {
    // At 44.1 kHz the two crossover delays span 0 through 2,047 frames each.
    for (upper, lower, delay) in [(1., 1., 0), (0.75, 0.25, 7), (0., 0., 4094)] {
        for single in [false, true] {
            let mut left = vec![0.; 8192];
            let mut right = left.clone();
            left[0] = 0.25;
            right[0] = -0.125;
            render_in_blocks(
                find("BezEQ2"),
                &[0.5, upper, 0.5, lower, 0.5],
                single,
                44_100.,
                127,
                &mut left,
                &mut right,
            );
            for (i, (l, r)) in left.into_iter().zip(right).enumerate() {
                let expected = if i == delay { 0.25 } else { 0. };
                assert!(
                    (l - expected).abs() < 1e-6 && (r + 0.5 * expected).abs() < 1e-6,
                    "delay {delay}, frame {i}: {l}, {r}"
                );
            }
        }
    }
}

#[test]
fn a_filter_sweep_keeps_the_return_without_a_burst_or_a_reset() {
    for name in ["Infinity", "Infinity2", "MatrixVerb"] {
        let d = find(name);
        let mut settings: Vec<_> = d.params.iter().map(|p| p.default).collect();
        let mut p = load_small(d);
        for render in [Vst3::process, Vst3::process_f32] {
            p.reset();
            let mut left = [0.; 1024];
            let mut right = left;
            let mut tail = 0f64;
            for block in 0..130 {
                settings[0] = if (32..=64).contains(&block) { 0. } else { 1. };
                left.fill(0.);
                right.fill(0.);
                if block == 0 {
                    left[0] = 0.25;
                    right[15] = -0.125;
                }
                if block < 4 {
                    for (i, x) in left.iter_mut().enumerate().skip(100) {
                        *x = 0.125 * ((block * 1024 + i) as f64 * 0.13).sin();
                    }
                }
                render(&mut p, 192_000., &settings, &mut left, &mut right);
                for x in left.iter().chain(&right) {
                    assert!(x.abs() < 0.3, "{name} block {block} peak {x}");
                    if block > 80 {
                        tail += x * x;
                    }
                }
            }
            assert!(tail > 1., "{name} lost its tail");
        }
    }
}

#[test]
fn bright_ambience_keeps_polarity_and_continuity_when_taps_align() {
    let mut p = load_small(find("BrightAmbience"));
    for render in [Vst3::process, Vst3::process_f32] {
        p.reset();
        let mut last = 0.0;
        for _ in 0..14 {
            let mut l = [0.5; 1024];
            let mut r = [-0.5; 1024];
            render(&mut p, 96000., &[1., 1., 0.], &mut l, &mut r);
            for (x, y) in l.into_iter().zip(r) {
                assert!(
                    (-1e-6..4.000001).contains(&x) && (x + y).abs() < 1e-6,
                    "returns {x}, {y}"
                );
                // A single new tap can add at most 0.5 / 4.
                assert!((x - last).abs() < 0.125001, "jump from {last} to {x}");
                last = x;
            }
        }
        assert!(last > 3.9);
    }
}

#[test]
fn bright_ambience_keeps_recording_while_dry() {
    let mut p = load_small(find("BrightAmbience"));
    let mut l = [0.5];
    let mut r = [-0.5];
    p.process(96000., &[0., 0., 0.], &mut l, &mut r);
    assert_eq!((l, r), ([0.5], [-0.5]));
    // Open the send over two milliseconds. The late half of the
    // cluster is still present after the gain has settled.
    let mut l = [0.; 313];
    let mut r = l;
    p.process(96000., &[1., 0., 0.], &mut l, &mut r);
    assert!(l[10] > 0. && l[10] < 0.125);
    assert_eq!([l[312], r[312]], [0.125, -0.125]);
}

#[test]
fn bright_ambience2_does_not_replay_an_old_echo_when_feedback_reopens() {
    let mut p = load_small(find("BrightAmbience2"));
    for render in [Vst3::process, Vst3::process_f32] {
        p.reset();
        let open = [0., 0., 1., 1.];
        let mut l = [0.; 6];
        let mut r = l;
        l[0] = 1.;
        render(&mut p, 44100., &open, &mut l, &mut r);
        assert!((l[5] - 1.).abs() < 1e-6);
        for _ in 0..64 {
            render(
                &mut p,
                44100.,
                &[0., 0., 0., 1.],
                &mut [0.; 1024],
                &mut [0.; 1024],
            );
        }
        let mut l = [0.; 64];
        let mut r = l;
        render(&mut p, 44100., &open, &mut l, &mut r);
        for x in l.into_iter().chain(r) {
            assert!(x.abs() < 1e-6, "replayed echo {x}");
        }
    }
}

#[test]
fn verbity_releases_its_last_reflection_in_the_dark() {
    let mut p = load_small(find("Verbity"));
    for render in [Vst3::process, Vst3::process_f32] {
        p.reset();
        // Shortest path at 44.1 kHz returns after 33 + 46 + 159 frames.
        let mut l = [0.; 239];
        let mut r = l;
        l[0] = 1.;
        render(&mut p, 44100., &[0., 0., 0., 1.], &mut l, &mut r);
        assert!(l[238].abs() > 0.1);
        for block in 0..8 {
            let mut l = [0.; 1024];
            let mut r = l;
            render(&mut p, 44100., &[0., 0., 1., 1.], &mut l, &mut r);
            if block == 0 {
                assert!(l[0].abs() > 0.1);
            }
            if block == 7 {
                for x in l.into_iter().chain(r) {
                    assert!(x.abs() < 1e-6, "stored output {x}");
                }
            }
        }
    }
}

#[test]
fn ultralight_sustains_reflections_below_the_impulse_peak() {
    let mut p = load_small(find("Ultralight"));
    for render in [Vst3::process, Vst3::process_f32] {
        for solid in [0., 1.] {
            p.reset();
            let mut last = 0_f64;
            for block in 0..1000 {
                let mut l = [0.; 960];
                let mut r = l;
                if block == 0 {
                    l[1] = 0.125;
                }
                render(
                    &mut p,
                    48000.,
                    &[0., 0., solid, 1., 0., 1., 0.],
                    &mut l,
                    &mut r,
                );
                assert!(r.iter().all(|x| x.abs() < 1e-4));
                let peak = l.into_iter().map(f64::abs).fold(0., f64::max);
                assert!(peak < 0.125, "block {block}, peak {peak}");
                if block >= 950 {
                    last = last.max(peak);
                }
            }
            if solid == 1. {
                assert!(
                    last > 0.005,
                    "tail fell below threshold in the final second"
                );
            }
        }
    }
}

#[test]
fn ultralight_sustained_drive_stays_bounded_at_maximum_decay() {
    let mut p = load_small(find("Ultralight"));
    for render in [Vst3::process, Vst3::process_f32] {
        p.reset();
        let mut peak = 0_f64;
        for _ in 0..150 {
            let mut l = [0.125; 960];
            let mut r = [-0.125; 960];
            render(
                &mut p,
                48000.,
                &[0., 0., 1., 1., 0., 1., 0.],
                &mut l,
                &mut r,
            );
            for (x, y) in l.into_iter().zip(r) {
                assert!((x + y).abs() < 1e-5);
                peak = peak.max(x.abs());
            }
        }
        assert!((1.0..2.0).contains(&peak), "{peak}");
    }
}

#[test]
fn predelay_monitor_does_not_charge_a_hidden_room() {
    for (name, base) in [
        ("Ultralight2", &[0f32, 1., 0., 0., 1., 0.][..]),
        ("Ultralight3", &[0., 1., 0., 0., 1., 0., 0., 0.]),
    ] {
        let mut p = load_small(find(name));
        for render in [Vst3::process, Vst3::process_f32] {
            for wall in [0., 1.] {
                let mut params = base.to_vec();
                params[1] = wall;
                p.reset();
                let mut reopened_peak = 0_f64;
                for block in 0..175 {
                    let level = if block < 150 { 0.125 } else { 0. };
                    let mut l = [level; 960];
                    let mut r = l;
                    if block == 150 {
                        params[0] = 0.11;
                    }
                    render(&mut p, 48000., &params, &mut l, &mut r);
                    if block == 149 {
                        assert!((l[959] - 0.125).abs() < 1e-6);
                    }
                    if block > 150 {
                        reopened_peak = l
                            .into_iter()
                            .chain(r)
                            .map(f64::abs)
                            .fold(reopened_peak, f64::max);
                    }
                }
                assert!(reopened_peak < 1e-5, "{name} hidden tail {reopened_peak}");
            }
        }
    }
}

#[test]
fn maximum_distance_releases_both_position_and_velocity() {
    for (name, base) in [
        ("FastDistance2", &[0f32][..]),
        ("Ultralight3", &[0., 1., 0., 0., 0., 0., 0., 0.]),
    ] {
        let mut p = load_small(find(name));
        for render in [Vst3::process, Vst3::process_f32] {
            for (rate, distance) in [(48000., 1.), (192000., 0.99)] {
                // Prime the full velocity path. Ultralight3 smoothly introduces
                // it over the first eighth of the control, from exact bypass.
                let mut start = base.to_vec();
                if name == "Ultralight3" {
                    *start.last_mut().unwrap() = 0.125;
                }
                let mut params = start.clone();
                *params.last_mut().unwrap() = distance;
                p.reset();
                let mut l = [0.25; 256];
                let mut r = [-0.25; 256];
                render(&mut p, rate, &start, &mut l, &mut r);
                assert!(l[255] > 0.24 && r[255] < -0.24);
                for block in 0..=32 {
                    l.fill(0.);
                    r.fill(0.);
                    let current = if block == 32 { base } else { &params };
                    render(&mut p, rate, current, &mut l, &mut r);
                    if block == 0 {
                        assert!(l[0] > 0.24);
                    }
                    if block >= 31 {
                        assert!(
                            l.iter().chain(&r).all(|x| x.abs() < 1e-6),
                            "{name} {rate} {block}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn tape_delay_does_not_replay_a_removed_slot_on_growth() {
    for process in [Vst3::process, Vst3::process_f32] {
        let mut fx = load_small(find("TapeDelay"));
        let mut run = |delay, input, frames: usize| {
            let mut peak = 0_f64;
            for start in (0..frames).step_by(1024) {
                let n = (frames - start).min(1024);
                let mut l = [input; 1024];
                let mut r = [input * -0.75; 1024];
                process(
                    &mut fx,
                    44100.,
                    &[0., 1., delay, 0., 0.5, 0.],
                    &mut l[..n],
                    &mut r[..n],
                );
                peak = l[..n]
                    .iter()
                    .chain(&r[..n])
                    .map(|x| x.abs())
                    .fold(peak, f64::max);
            }
            peak
        };
        // The chase crosses 9,000 four times at 2,251, 5,252,
        // 9,753 and 18,754 ticks. At 19,000 it next writes slot 4.
        run(4. / 44000., 0., 19000);
        // The two 44-tick control ramps feed integer targets to the
        // counter. The switch to 3 occurs at tick 2,289, just before
        // the pulse in slot 4 could have been read.
        run(0., 0., 2285);
        run(0., 0.25, 1);
        run(0., 0., 3);
        run(3. / 44000., 0., 8200);
        // Grow away from the write head and test the entire return,
        // including the first wrap through slot 4 on tick 8,901.
        let peak = run(4. / 44000., 0., 9000);
        assert!(peak < 1e-6, "removed slot replayed {peak}");
    }
}

#[test]
fn phase_nudge_initializes_returning_taps_at_both_ends_of_the_dial() {
    let d = find("PhaseNudge");
    for render in [Vst3::process, Vst3::process_f32] {
        for phase in [1., 1_f32.next_down()] {
            let probe = |gap: usize| {
                let mut p = load_small(d);
                render(&mut p, 44_100., &[phase, 1.], &mut [0.5], &mut [-0.5]);
                let mut remaining = gap;
                while remaining > 0 {
                    let n = remaining.min(1024);
                    render(
                        &mut p,
                        44_100.,
                        &[0., 1.],
                        &mut [0.; 1024][..n],
                        &mut [0.; 1024][..n],
                    );
                    remaining -= n;
                }
                let mut left = vec![0.; 3200];
                let mut right = vec![0.; 3200];
                for (l, r) in left.chunks_mut(127).zip(right.chunks_mut(127)) {
                    render(&mut p, 44_100., &[1., 1.], l, r);
                }
                [left, right]
            };
            // The running all-pass still holds this impulse after a brief change.
            let [left, right] = probe(8);
            let arrival = if phase == 1. { 1491 } else { 1490 };
            assert!(
                left[arrival] > 0.29 && right[arrival] < -0.29,
                "phase {phase}, arrival {arrival}"
            );
            for channel in probe(8192) {
                let peak = channel.into_iter().map(f64::abs).fold(0., f64::max);
                assert!(peak < 1e-6, "phase {phase} replayed {peak}");
            }
        }
    }
}

#[test]
fn tape_speed_edits_begin_on_the_existing_waveform() {
    // A 1x to 26x tape acceleration will eventually produce steep slopes.
    // Compare against the unedited recording just as the speed starts to
    // change, then verify the bend does arrive.
    for (name, motion) in [("PitchDelay", 0.5), ("TapeDelay2", 0.)] {
        let mut p = load_small(find(name));
        for render in [Vst3::process, Vst3::process_f32] {
            for hz in [44_100, 48_000, 88_200, 96_000, 176_400, 192_000] {
                let frames = hz * 2 + hz / 5 + 27;
                let rate = hz as f64;
                let mut probe = |time| {
                    p.reset();
                    let lag = find(name).latency_at(rate) as usize;
                    let mut l: Vec<_> = (0..frames + lag + 100 * hz / 44_100)
                        .map(|i| {
                            (std::f64::consts::TAU * (i as f64 * 150. / rate + 0.19)).sin() * 0.25
                        })
                        .collect();
                    let mut r = l.clone();
                    let params = |t| [t, 0., 0.5, 0., motion, 1.];
                    for (x, y) in l[..frames]
                        .chunks_mut(1024)
                        .zip(r[..frames].chunks_mut(1024))
                    {
                        render(&mut p, rate, &params(0.), x, y);
                    }
                    render(
                        &mut p,
                        rate,
                        &params(time),
                        &mut l[frames..],
                        &mut r[frames..],
                    );
                    l.split_off(frames + lag)
                };
                let held = probe(0.);
                let moved = probe(1.);
                let difference = |ticks| {
                    (0..ticks * hz / 44_100)
                        .map(|i| (held[i] - moved[i]).abs())
                        .fold(0., f64::max)
                };
                assert!(
                    difference(4) < 0.008,
                    "{name} {hz} attack {}",
                    difference(4)
                );
                assert!(difference(100) > 0.1, "{name} {hz} missed speed change");
            }
        }
    }
}

#[test]
fn delay_heads_ignore_tuning_between_clock_ticks() {
    for (name, motion) in [("PitchDelay", 0.5), ("TapeDelay2", 0.)] {
        let settings = [1., 0.25, 0.42, 0.75, motion, 1.];
        let between = [1., 0.25, 1., 0., motion, 1.];
        let mut fixed = load_small(find(name));
        let mut moved = load_small(find(name));
        for render in [Vst3::process, Vst3::process_f32] {
            fixed.reset();
            moved.reset();
            let mut peak = 0_f64;
            // At 192 kHz, 640 frames span exactly 147 design periods.
            // Prime t=0 before editing. Frames 1, 2 and 3 lie strictly
            // between the first two centered capture instants.
            for effect in [&mut fixed, &mut moved] {
                render(effect, 192000., &settings, &mut [0.], &mut [0.]);
            }
            for block in 0..44 {
                render(&mut fixed, 192_000., &settings, &mut [0.; 3], &mut [0.; 3]);
                render(&mut moved, 192_000., &between, &mut [0.; 3], &mut [0.; 3]);
                let mut l = [0.; 637];
                let mut r = l;
                if block == 0 {
                    l[636] = 0.5;
                    r[636] = -0.25;
                }
                let mut x = l;
                let mut y = r;
                render(&mut fixed, 192_000., &settings, &mut l, &mut r);
                render(&mut moved, 192_000., &settings, &mut x, &mut y);
                for (actual, expected) in x.into_iter().chain(y).zip(l.into_iter().chain(r)) {
                    assert_eq!(actual, expected, "{name} block {block}");
                    peak = peak.max(expected.abs());
                }
            }
            assert!(peak > 1e-3, "{name} did not return the recorded pulse");
        }
    }
}

#[test]
fn tape_flutter_keeps_moving_after_a_large_input() {
    let mut p = load_small(find("TapeDelay2"));
    for render in [Vst3::process, Vst3::process_f32] {
        let mut pulse = |extra: f64| {
            p.reset();
            let settings = [1., 0., 0.58, 0.2, 0., 1.];
            render(&mut p, 44_100., &settings, &mut [2_147_483_648.], &mut [0.]);
            render(&mut p, 44_100., &settings, &mut [extra; 32], &mut [0.; 32]);
            // Clear the recorded burst with Flutter off, then time a fresh echo.
            for _ in 0..12 {
                render(&mut p, 44_100., &settings, &mut [0.; 1024], &mut [0.; 1024]);
            }
            let mut flutter = settings;
            flutter[4] = 1.;
            let mut peaks = [(0., 0); 2];
            for block in 0..4 {
                let mut l = [0.; 1024];
                if block == 0 {
                    l[0] = 0.25;
                }
                let mut r = l;
                render(&mut p, 44_100., &flutter, &mut l, &mut r);
                for (peak, channel) in peaks.iter_mut().zip([&l, &r]) {
                    for (i, x) in channel.iter().enumerate() {
                        if x.abs() > peak.0 {
                            *peak = (x.abs(), block * 1024 + i);
                        }
                    }
                }
            }
            assert!(peaks.iter().all(|p| p.0 > 1e-3));
            peaks.map(|p| p.1)
        };
        let quiet = pulse(0.);
        let driven = pulse(1.);
        assert_eq!(quiet[1], driven[1]);
        assert_ne!(quiet[0], driven[0], "flutter stopped at {quiet:?}");
    }
}

#[test]
fn closed_room_filters_release_the_last_sample() {
    // Close the filter on a known nonzero sample. Chamber's first
    // reflection takes 9 + 67 + 469 frames at the smallest size.
    for (name, settings, frames, control, closed) in [
        ("Chamber", &[0., 0., 1., 0., 1.][..], 1, 2, 0.),
        ("Chamber", &[0., 0., 0., 0., 1.], 546, 3, 1.),
        ("Galactic", &[1., 1., 0., 0., 1.], 2048, 1, 0.),
        ("Galactic3", &[1., 1., 0., 1., 0., 1.], 2048, 1, 0.),
    ] {
        let mut p = load_small(find(name));
        for render in [Vst3::process, Vst3::process_f32] {
            p.reset();
            let mut l = vec![0.; frames];
            let mut r = l.clone();
            l[0] = if frames == 1 { 0.5 } else { 1.0 };
            for (x, y) in l.chunks_mut(1024).zip(r.chunks_mut(1024)) {
                render(&mut p, 44_100., settings, x, y);
            }
            let mut params = settings.to_vec();
            params[control] = closed;
            let mut peak = 0.0_f64;
            for block in 0..8 {
                let mut left = [0.; 1024];
                let mut right = left;
                render(&mut p, 44_100., &params, &mut left, &mut right);
                if frames > 1 && block == 0 {
                    // The output filter should decay, not cut the tail.
                    let before = l[frames - 1].abs().max(r[frames - 1].abs());
                    assert!(before > 0.001);
                    let after = left[0].abs().max(right[0].abs());
                    assert!(after > before * 0.98 && after < before);
                }
                for sample in left.into_iter().chain(right) {
                    peak = peak.max(sample.abs());
                    if block == 7 {
                        assert!(
                            sample.abs() < 1e-6,
                            "{name} control {control} held {sample}"
                        );
                    }
                }
            }
            assert!(peak > 1e-4);
        }
    }
}

#[test]
fn reopening_the_room_filter_does_not_restore_stale_audio() {
    for (name, derez) in [("kCathedral4", 1.0), ("kGuitarHall2", 0.5)] {
        let mut room = load_small(find(name));
        let active = [0., derez, 0., 0., 0., 1.];
        let bypass = [0., derez, 1., 0., 0., 1.];
        for render in [Vst3::process, Vst3::process_f32] {
            for intermittent in [false, true] {
                room.reset();
                let mut left = [0.; 1024];
                let mut right = left;
                for _ in 0..32 {
                    left.fill(0.25);
                    right.fill(0.25);
                    render(&mut room, 44_100., &active, &mut left, &mut right);
                }
                for _ in 0..128 {
                    left.fill(0.);
                    right.fill(0.);
                    render(&mut room, 44_100., &bypass, &mut left, &mut right);
                    if intermittent {
                        render(&mut room, 44_100., &active, &mut [0.], &mut [0.]);
                    }
                }
                for _ in 0..64 {
                    left.fill(0.);
                    right.fill(0.);
                    render(&mut room, 44_100., &active, &mut left, &mut right);
                    assert!(
                        left.iter().chain(&right).all(|x| x.abs() < 1e-6),
                        "{name} intermittent {intermittent}"
                    );
                }
            }
        }
    }
}
