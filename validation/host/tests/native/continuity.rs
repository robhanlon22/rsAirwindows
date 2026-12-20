//! A host can split a buffer even when no controls change. Check the
//! processors whose histories or steady gains once depended on that split.
use super::{find, load};
use airwindows_dsp::Metadata;
use std::f64::consts::TAU;

struct Passage<'a> {
    effect: &'a Metadata,
    rate: f64,
    // Some processors deliberately ramp over the first block. Only give
    // those processors an identical introduction before splitting audio.
    intro: Option<&'a [f32]>,
}

impl<'a> Passage<'a> {
    fn from_start(effect: &'a Metadata) -> Self {
        Self {
            effect,
            rate: 44_100.,
            intro: None,
        }
    }

    fn render(&self, single: bool, block: usize, sections: &[(usize, &[f32])]) -> [Vec<f64>; 2] {
        let mut processor = load(self.effect);
        let start = if self.intro.is_some() { 1024 } else { 0 };
        let frames = start + sections.iter().map(|(n, _)| n).sum::<usize>();
        let mut left = vec![0.; frames];
        let mut right = left.clone();
        for (index, (l, r)) in left.iter_mut().zip(&mut right).enumerate() {
            if (11 * 1024..12 * 1024).contains(&index) {
                continue;
            }
            let phase = TAU * index as f64 / self.rate;
            *l = 0.47 * (997. * phase).sin() + 0.13 * (251. * phase).cos();
            *r = 0.24 * (119. * phase).cos() - 0.33 * (2093. * phase).sin();
        }
        let mut process = |controls: &[f32], l: &mut [f64], r: &mut [f64]| {
            if single {
                processor.process_f32(self.rate, controls, l, r);
            } else {
                processor.process(self.rate, controls, l, r);
            }
        };

        if let Some(controls) = self.intro {
            process(controls, &mut left[..start], &mut right[..start]);
        }
        let mut offset = start;
        for &(n, controls) in sections {
            let end = offset + n;
            for (l, r) in left[offset..end]
                .chunks_mut(block)
                .zip(right[offset..end].chunks_mut(block))
            {
                process(controls, l, r);
            }
            offset = end;
        }
        [left, right]
    }

    fn check(&self, sections: &[(usize, &[f32])]) {
        for single in [false, true] {
            let base = self.render(single, 1024, sections);
            for block in [1, 31, 257] {
                let other = self.render(single, block, sections);
                for (lane, (a, b)) in base.iter().zip(&other).enumerate() {
                    for (n, (x, y)) in a.iter().zip(b).enumerate() {
                        assert_eq!(
                            x, y,
                            "{} single={single}, block={block}, lane={lane}, frame={n}",
                            self.effect.name
                        );
                    }
                }
            }
        }
    }
}

fn check(effect: &Metadata, rate: f64, controls: &[f32]) {
    Passage {
        effect,
        rate,
        intro: Some(controls),
    }
    .check(&[(24 * 1024, controls)]);
}

#[test]
fn repeated_control_values_leave_the_smoothing_speed_alone() {
    let controls = [
        (
            find("Capacitor"),
            &[0.4, 0.125, 0.75][..],
            &[0.875, 0.35, 0.3][..],
        ),
        (
            find("Capacitor2"),
            &[0.3, 0.19, 0.7, 1.][..],
            &[0.8, 0.0, 0.7, 0.2][..],
        ),
        (find("Tremolo"), &[0.7, 1.][..], &[0.3, 0.6][..]),
        (find("VoiceTrick"), &[0.18][..], &[0.95][..]),
    ];
    for (effect, first, second) in controls {
        for rate in [44_100., 192_000.] {
            Passage {
                effect,
                rate,
                intro: None,
            }
            .check(&[(1_024, first), (2_048, second), (257, first)]);
        }
    }
}

#[test]
fn ultrasonic_filter_keeps_its_history_between_calls() {
    check(find("PurestWarm2"), 192_000., &[0., 0.]);
}

#[test]
fn surge_keeps_tracking_the_detector_on_quiet_passages() {
    check(find("Surge"), 44_100., &[1., 1.]);
}

#[test]
fn surge_mono_keeps_both_detectors_running() {
    check(find("SurgeMono"), 44_100., &[1., 1.]);
}

#[test]
fn clipped_corners_can_continue_on_the_next_call() {
    check(find("OneCornerClip"), 44_100., &[1.; 5]);
}

#[test]
fn fracture_does_not_modulate_steady_drive() {
    check(find("Fracture2"), 44_100., &[1.; 5]);
}

#[test]
fn reverb_clock_starts_at_the_preset_and_keeps_the_last_return_level() {
    let passage = Passage::from_start(find("kCosmos"));
    passage.check(&[(24 * 1024, &[0.5, 1., 0.5, 0.5, 0., 0.5])]);
    passage.check(&[(32 * 1024, &[0.77, 0.6, 0.4, 0.8, 0., 1.])]);
}

#[test]
fn pitch_feedback_follows_the_taps_between_repeats() {
    Passage {
        effect: find("PitchDelay"),
        rate: 48_000.,
        intro: None,
    }
    .check(&[(65_536, &[0.77, 1., 0.5, 0.02, 0.5, 1.])]);
}

#[test]
fn hall_detects_the_same_energy_across_calls_and_nonlin_moves() {
    Passage::from_start(find("NonlinearSpace")).check(&[
        (9_347, &[0.3, 0.5, 0.5, 0.5, 1., 1.]),
        (16_384, &[0.3, 0.5, 0.5, 0.5, 0., 1.]),
    ]);
}

#[test]
fn one_corner_clip_passes_unclipped_samples_at_zero_db() {
    let desc = find("OneCornerClip");
    let controls = desc.params.iter().map(|p| p.default).collect::<Vec<_>>();
    for single in [false, true] {
        let mut plugin = load(desc);
        let mut l = [0.5, 0., -0.25];
        let mut r = [-0.25, 0.5, 0.];
        let input = [l, r];
        if single {
            plugin.process_f32(44100., &controls, &mut l, &mut r);
        } else {
            plugin.process(44100., &controls, &mut l, &mut r);
        }
        assert_eq!([l, r], input);
    }
}

#[test]
fn one_corner_clip_default_voicing_uses_the_golden_ratio() {
    let desc = find("OneCornerClip");
    let mut effect = load(desc);
    let controls = desc.params.iter().map(|p| p.default).collect::<Vec<_>>();
    let mut left = [0.25, 1.];
    let mut right = [-0.25, -1.];
    effect.process(44100., &controls, &mut left, &mut right);
    let voice = 0.6180339887498949;
    let expected = 0.25 * voice + f64::from(controls[1]) * (1. - voice);
    assert_eq!(left[1], expected);
    assert_eq!(right[1], -expected);
}

#[test]
fn changing_one_threshold_rearms_only_that_corner() {
    let mut effect = load(find("OneCornerClip"));
    let mut left = [0.25, 1.];
    let mut right = [-0.25, -1.];
    effect.process(44_100., &[1. / 3., 0.5, 0.5, 1., 1.], &mut left, &mut right);
    assert_eq!([left[1], right[1]], [0.25, -0.25]);
    let mut left = [0.4];
    let mut right = [-0.4];
    effect.process(
        44_100.,
        &[1. / 3., 0.75, 0.5, 1., 1.],
        &mut left,
        &mut right,
    );
    assert_eq!([left[0], right[0]], [0.4, -0.25]);
}

#[test]
fn a_drive_change_follows_elapsed_time_across_blocks() {
    let mut effect = load(find("Fracture2"));
    for (drive, order) in [(0.125f32, 0), (0.5, 6)] {
        effect.reset();
        let open = [drive, order as f32 / 8., 1., 1., 1.];
        let mut first = [0.125; 4];
        effect.process(44_100., &open, &mut first, &mut [-0.125; 4]);
        let mut phase = 10. * f64::from(drive) * 0.125;
        for _ in 0..order {
            phase *= phase.abs() + 1.;
        }
        assert_eq!(first, [phase.sin(); 4]);

        let mut l = [0.125; 92];
        let mut r = [-0.125; 92];
        let mut muted = open;
        muted[0] = 0.;
        for (a, b) in l.chunks_mut(4).zip(r.chunks_mut(4)) {
            effect.process(44_100., &muted, a, b);
        }
        // The recursive phase can spin through many cycles in one
        // parameter step. Check every frame of the two complete waves'
        // 2 ms fade, through the last fractional step and the next call.
        for (i, (&a, &b)) in l.iter().zip(&r).enumerate() {
            let t = ((i + 1) as f64 / 88.2).min(1.);
            let remaining = 1. - t * t * (3. - 2. * t);
            let expected = phase.sin() * remaining;
            assert!(
                (a - expected).abs() < 1e-12,
                "order {order}, frame {i}: {a} vs {expected}"
            );
            assert_eq!(b, -a);
        }
        assert_eq!(l[88], 0.);
    }
}

#[test]
fn res_eq_startup_and_retuning_are_independent_of_block_splits() {
    let mut one = [0.; 9];
    one[0] = 0.23;
    one[8] = 1.;
    let two = [0.53; 9];
    let three = [1.; 9];
    Passage::from_start(find("ResEQ")).check(&[
        (256, &one),
        (7, &two),
        (17, &three),
        (1, &one),
        (137, &two),
    ]);
}

#[test]
fn pocket_verbs_retunes_both_banks_without_counting_callbacks() {
    for mode in [0., 0.2, 0.4, 0.55, 0.75, 1.] {
        let a = [mode, 0.5, 0., 1.];
        let b = [mode, 1., 0., 1.];
        let c = [mode, 0., 0., 1.];
        Passage::from_start(find("PocketVerbs")).check(&[
            (4096, &a),
            (13, &b),
            (7, &c),
            (17, &a),
            (5193, &c),
            (8192, &b),
        ]);
    }
}

#[test]
fn size_changes_beyond_the_longest_delay_do_not_erase_echoes() {
    for single in [false, true] {
        let a = [0.55, 1., 0., 1.];
        let b = [0.55, 0.75, 0., 1.];
        let passage = Passage::from_start(find("PocketVerbs"));
        let steady = passage.render(single, 64, &[(10_000, &a), (8000, &a)]);
        let moving = passage.render(single, 64, &[(10_000, &a), (8000, &b)]);
        for (first, second) in steady.iter().zip(&moving) {
            for (i, (x, y)) in first.iter().zip(second).enumerate() {
                assert_eq!(x, y, "single={single}, frame={i}");
            }
        }
    }
}
