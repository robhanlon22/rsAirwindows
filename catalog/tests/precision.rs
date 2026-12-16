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

/// Slow voicing used to leave a loud oscillation after the input stopped.
#[test]
fn bass_gate_releases_the_filter_and_both_resonators() {
    let controls = [1., 0.5, 1., 1., 0., 1., 1., 0., 1., 1.];
    for d in [&rs_dub_sub::DESCRIPTOR, &rs_dub_center::DESCRIPTOR] {
        for single in [false, true] {
            for rate in [44_100., 192_000.] {
                let mut fx = (d.create)();
                let mut peak = 0f64;
                let mut residual = 0f64;
                for block in 0..96 {
                    let mut left = [0.; 256];
                    if block < 32 {
                        for (i, x) in left.iter_mut().enumerate() {
                            let t = TAU * (block * 256 + i) as f64 / rate;
                            *x = 0.75 * (73. * t).sin() + 0.15 * (997. * t).cos();
                        }
                    }
                    let mut right = left;
                    if single {
                        fx.process_f32(rate, &controls, &mut left, &mut right);
                    } else {
                        fx.process(rate, &controls, &mut left, &mut right);
                    }
                    for sample in left.into_iter().chain(right) {
                        assert!(sample.is_finite());
                        peak = peak.max(sample.abs());
                        if block >= 80 {
                            residual = residual.max(sample.abs());
                        }
                    }
                }
                assert!(
                    (0.1..12.).contains(&peak) && residual < 1e-6,
                    "{} single={single}, {rate} Hz, peak={peak}, residual={residual}",
                    d.name
                );
            }
        }
    }
}
