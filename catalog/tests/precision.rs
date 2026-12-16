//! Changing the host word length must keep control laws, gain and timing.
#![forbid(unsafe_code)]
use airwindows_dsp::Descriptor;
use std::f64::consts::TAU;

fn render(d: &Descriptor, controls: &[f32], single: bool) -> [Vec<f64>; 2] {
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
    let mut fx = (d.create)();
    for (l, r) in left.chunks_mut(257).zip(right.chunks_mut(257)) {
        if single {
            fx.process_f32(48_000., controls, l, r);
        } else {
            fx.process(48_000., controls, l, r);
        }
    }
    [left, right]
}

fn check(d: &Descriptor, controls: &[f32]) {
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
    for d in [&rs_dub_sub::DESCRIPTOR, &rs_dub_center::DESCRIPTOR] {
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
            let closed = render(&rs_lowpass2::DESCRIPTOR, &[0., tightness, 1., 1.], single);
            assert!(
                closed.iter().flatten().all(|x| x.abs() < 1e-7),
                "tightness {tightness}, single={single}"
            );
        }
    }
}

#[test]
fn tiny_room_returns_the_same_wet_level() {
    check(&rs_verb_tiny::DESCRIPTOR, &[0.5, 1., 1., 0., 1.]);
}

#[test]
fn tape_cuts_the_signal_before_the_head_bump() {
    check(&rs_tape::DESCRIPTOR, &[0.1, 1.]);
}

#[test]
fn dust_mask_reads_the_float_mantissa_on_both_paths() {
    for bunny in [0., 0.45, 1.] {
        check(&rs_dust_bunny::DESCRIPTOR, &[bunny]);
    }
}

#[test]
fn expander_tracks_the_displayed_window() {
    let d = &rs_compresaturator::DESCRIPTOR;
    check(d, &[1., 1., 0.2, 1., 1.]);
    for (value, frames) in [(0., "50"), (0.5, "1250"), (1., "5000")] {
        assert_eq!(d.display(2, value), frames);
        let parsed = d
            .parse_display(2, frames)
            .expect("displayed window is editable");
        assert_eq!(d.display(2, f64::from(parsed as f32)), frames);
    }
}

#[test]
fn to_tape9_mono_and_stereo_apply_the_same_input_gain() {
    // Stop flutter and the head bump. Their controls intentionally
    // differ between stereo and the independent mono channels.
    for drive in [0.1, 0.25, 0.5, 0.75, 1.0] {
        let params = [drive, 0.5, 0.5, 0., 0., 0.5, 0., 0.5, 0.5];
        for single in [false, true] {
            let stereo = render(&rs_to_tape9::DESCRIPTOR, &params, single);
            let mono = render(&rs_to_tape9_mono::DESCRIPTOR, &params, single);
            // The left channels start with the same dither seed.
            assert!(stereo[0].iter().any(|x| x.abs() > 1e-3));
            for (i, (x, y)) in stereo[0].iter().zip(&mono[0]).enumerate() {
                assert!(
                    (x - y).abs() < 1e-6,
                    "drive={drive}, single={single}, frame {i}, stereo {x}, mono {y}"
                );
            }
        }
    }
}
