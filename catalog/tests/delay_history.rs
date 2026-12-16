//! Boundary impulses and fixed-control renders exercise delay history and timing.
#![forbid(unsafe_code)]
use airwindows_dsp::{Descriptor, noise, quantize};

fn render(
    desc: &Descriptor,
    params: &[f32],
    single: bool,
    rate: f64,
    block: usize,
    left: &mut [f64],
    right: &mut [f64],
) {
    let mut effect = (desc.create)();
    for (l, r) in left.chunks_mut(block).zip(right.chunks_mut(block)) {
        if single {
            effect.process_f32(rate, params, l, r);
        } else {
            effect.process(rate, params, l, r);
        }
    }
}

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
        render(
            &rs_bright_ambience::DESCRIPTOR,
            &[1., 0., 0.],
            single,
            44100.,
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
        render(
            &rs_ad_clip7::DESCRIPTOR,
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
fn boost_cannot_poison_the_adclip7_enhancement_filters() {
    for single in [false, true] {
        let mut left = vec![0.; 8192];
        let mut right = left.clone();
        left[1] = f64::from(f32::MAX);
        right[2] = -f64::from(f32::MAX);
        render(
            &rs_ad_clip7::DESCRIPTOR,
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
fn node_dither_subtracts_the_draw_from_the_requested_frame() {
    let signal = 0.25;
    let mut left = vec![signal; 5000];
    let mut right = left.clone();
    // Maximum Node at 44.1 kHz delays exactly 100 samples.
    render(
        &rs_node_dither::DESCRIPTOR,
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
        render(
            &rs_hull::DESCRIPTOR,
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
    for desc in [&rs_star_child::DESCRIPTOR, &rs_star_child2::DESCRIPTOR] {
        for single in [false, true] {
            for at in [0, 22_051, 32_768] {
                let mut left = vec![0.; at + 16_000];
                let mut right = left.clone();
                left[at] = 1.;
                render(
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
    for desc in [&rs_star_child::DESCRIPTOR, &rs_star_child2::DESCRIPTOR] {
        for single in [false, true] {
            for rate in [44_100., 132_300.] {
                let process = |block| {
                    let mut l = (0..8_192)
                        .map(|i| (f64::from(i) * 0.13).sin() * 0.25)
                        .collect::<Vec<_>>();
                    let mut r = vec![0.; l.len()];
                    render(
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
            let mut fx = (rs_golem::DESCRIPTOR.create)();
            let mut l = vec![0.25; frames];
            let mut r = vec![-0.125; frames];
            fx.process(44_100., &[0.5, from, phase], &mut l, &mut r);
            l.fill(0.);
            r.fill(0.);
            fx.process(44_100., &[0.5, to, phase], &mut l, &mut r);
            for sample in l.into_iter().chain(r) {
                assert!(
                    (sample - expected).abs() < 1e-7,
                    "{from} to {to} gave {sample}"
                );
            }
        }
    }
}

#[test]
fn equal_width_and_center_still_record_the_side_signal() {
    // Width stays fixed so changing only Center does not alter the
    // recorded side signal. The first delayed side must be identical.
    let start = |center| {
        let mut fx = (rs_wider::DESCRIPTOR.create)();
        fx.process(
            44_100.,
            &[1., center, 1.],
            &mut [0.125; 64],
            &mut [-0.125; 64],
        );
        let mut l = [0.; 64];
        let mut r = l;
        fx.process(44_100., &[1., 0., 1.], &mut l, &mut r);
        (l, r)
    };
    let steady = start(0.);
    assert!(steady.0[0] > 0.1);
    assert_eq!(start(1.), steady);
}

#[test]
fn chorus_ensemble_has_no_full_buffer_echo_at_short_ranges() {
    for range in [0., 0.04] {
        let mut l = vec![0.; 8200];
        let mut r = l.clone();
        l[0] = 0.25;
        r[0] = -0.125;
        render(
            &rs_chorus_ensemble::DESCRIPTOR,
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
fn longer_delays_do_not_reveal_a_previous_note_after_silence() {
    // Disable regeneration. The remaining delay times are shorter
    // than the silent interval, even with a full buffer.
    for (desc, active, index) in [
        (&rs_stereo_ensemble::DESCRIPTOR, &[1., 1.][..], 0),
        (&rs_disintegrate::DESCRIPTOR, &[1., 1., 1., 0.77, 1.], 2),
        (
            &rs_take_care::DESCRIPTOR,
            &[0.15, 0.5, 0.5, 0., 0.5, 1., 1., 1.],
            5,
        ),
    ] {
        let render_tail = |peak: f64| {
            let mut effect = (desc.create)();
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
            quiet[index] = 0.;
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
            "{} returned {peak} from an old note",
            desc.name
        );
    }
}
#[test]
fn disintegrate_releases_dc_when_the_output_filter_closes() {
    for filter in [1., 0.999999] {
        let mut fx = (rs_disintegrate::DESCRIPTOR.create)();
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
