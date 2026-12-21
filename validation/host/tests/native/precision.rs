//! Changing the host word length must keep control laws, gain and timing.
use super::{find, load};
use airwindows_dsp::Metadata;
use std::f64::consts::TAU;

fn render(d: &Metadata, controls: &[f32], single: bool) -> [Vec<f64>; 2] {
    // Use identical, exactly representable inputs on both paths.
    let mut left = Vec::with_capacity(8192);
    let mut right = Vec::with_capacity(8192);
    for i in 0..8192 {
        let t = TAU * f64::from(i) / 48000.;
        left.push(f64::from(
            (0.6 * (997. * t).cos() + 0.3 * (73. * t).sin()) as f32,
        ));
        right.push(f64::from(
            (0.4 * (137. * t).cos() - 0.2 * (2191. * t).sin()) as f32,
        ));
    }
    let mut fx = load(d);
    for (l, r) in left.chunks_mut(257).zip(right.chunks_mut(257)) {
        if single {
            fx.process_f32(48_000., controls, l, r);
        } else {
            fx.process(48_000., controls, l, r);
        }
    }
    [left, right]
}

fn check(d: &Metadata, controls: &[f32]) {
    let double = render(d, controls, false);
    let single = render(d, controls, true);
    for (lane, (a, b)) in double.iter().zip(&single).enumerate() {
        for (i, (x, y)) in a.iter().zip(b).enumerate() {
            // The single path may still add exponent-scaled output dither.
            assert!(
                (x - y).abs() <= 1e-6 * x.abs().max(1.),
                "{} lane {lane} frame {i} at {controls:?}, double {x} single {y}",
                d.name
            );
        }
    }
}

#[test]
fn dub_outputs_are_silent_at_center_and_invert_below_it() {
    for d in [find("DubSub"), find("DubCenter")] {
        let mut controls = d.params.iter().map(|p| p.default).collect::<Vec<_>>();
        for single in [false, true] {
            let muted = render(d, &controls, single);
            assert!(
                muted.iter().flatten().all(|x| x.abs() < 1e-7),
                "{} single={single}",
                d.name
            );
            for output in [1, 5, 8] {
                controls[output] = 0.;
                let inverted = render(d, &controls, single);
                controls[output] = 1.;
                let forward = render(d, &controls, single);
                assert!(forward.iter().flatten().any(|x| x.abs() > 1e-4));
                for (x, y) in inverted.iter().flatten().zip(forward.iter().flatten()) {
                    assert!(
                        (x + y).abs() < 2e-6 * x.abs().max(1.),
                        "{} single={single} output {output}",
                        d.name
                    );
                }
                controls[output] = 0.5;
            }
        }
    }
}

#[test]
fn tightness_cannot_open_a_closed_lowpass() {
    for tightness in [0., 0.1, 0.75, 1.] {
        for single in [false, true] {
            let closed = render(find("Lowpass2"), &[0., tightness, 1., 1.], single);
            assert!(
                closed.iter().flatten().all(|x| x.abs() < 1e-7),
                "tightness {tightness}, single={single}"
            );
        }
    }
}

#[test]
fn tiny_room_returns_the_same_wet_level() {
    check(find("VerbTiny"), &[0.5, 1., 1., 0., 1.]);
}

#[test]
fn tape_cuts_the_signal_before_the_head_bump() {
    check(find("Tape"), &[0.1, 1.]);
}

#[test]
fn dust_mask_reads_the_float_mantissa_on_both_paths() {
    for bunny in [0., 0.45, 1.] {
        check(find("DustBunny"), &[bunny]);
    }
}

#[test]
fn expander_tracks_the_displayed_window() {
    let d = find("Compresaturator");
    check(d, &[1., 1., 0.2, 1., 1.]);
    assert_eq!(d.unit(2), "ms");
    for (value, ms) in [(0., "1.1338"), (0.5, "28.3447"), (1., "113.3787")] {
        assert_eq!(d.display(2, value), ms);
        let parsed = d
            .parse_display(2, ms)
            .expect("displayed window is editable");
        assert_eq!(d.display(2, f64::from(parsed as f32)), ms);
    }
}

#[test]
fn to_tape9_preserves_the_mono_and_stereo_drive_curves() {
    // Original AU mono and VST stereo, with flutter and head bump
    // disabled. At unity the two paths agree. Away from unity the
    // mono AU applies drive again between hysteresis and saturation.
    for (drive, mono_db, stereo_db) in [
        (0.25, -67.0908, -55.0511),
        (0.5, -43.0096, -43.0096),
        (0.75, -28.9382, -35.9657),
        (1., -19.0007, -30.9683),
    ] {
        let params = [drive, 0.5, 0.5, 0., 0., 0.5, 0., 0.5, 0.5];
        for (name, expected) in [("ToTape9Mono", mono_db), ("ToTape9", stereo_db)] {
            let mut fx = load(find(name));
            for process in [super::Vst3::process, super::Vst3::process_f32] {
                fx.reset();
                let mut left: Vec<_> = (0..8192)
                    .map(|i| 0.01 * (TAU * 997. * f64::from(i) / 44100.).cos())
                    .collect();
                let mut right: Vec<_> = left.iter().map(|x| -x).collect();
                for (l, r) in left.chunks_mut(257).zip(right.chunks_mut(257)) {
                    process(&mut fx, 44100., &params, l, r);
                }
                for side in [left, right] {
                    let power = side[4096..].iter().map(|x| x * x).sum::<f64>() / 4096.;
                    let db = 10. * power.log10();
                    assert!(
                        (db - expected).abs() < 0.01,
                        "{name} drive {drive} measured {db} dB"
                    );
                }
            }
        }
    }
    let neutral = [0.5, 0.5, 0.5, 0., 0., 0.5, 0., 0.5, 0.5];
    for single in [false, true] {
        let stereo = render(find("ToTape9"), &neutral, single);
        let mono = render(find("ToTape9Mono"), &neutral, single);
        assert!(
            stereo[0]
                .iter()
                .zip(&mono[0])
                .all(|(x, y)| (x - y).abs() < 1e-6)
        );
    }
}
