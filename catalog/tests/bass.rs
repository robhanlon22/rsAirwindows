//! Bass filters must stop exciting the next octave when a note ends.
#![forbid(unsafe_code)]
use airwindows_dsp::Descriptor;
use std::f64::consts::TAU;

fn check_release(d: &Descriptor, playing: &[f32], released: &[f32], limit: f64) {
    for single in [false, true] {
        for rate in [44_100., 192_000.] {
            let mut fx = (d.create)();
            let mut peak = 0f64;
            let mut residual = 0f64;
            for block in 0..96 {
                let mut left = [0.; 256];
                let controls = if block < 32 {
                    for (i, x) in left.iter_mut().enumerate() {
                        let t = TAU * (block * 256 + i) as f64 / rate;
                        *x = 0.75 * (73. * t).sin() + 0.15 * (997. * t).cos();
                    }
                    playing
                } else {
                    released
                };
                let mut right = left;
                if single {
                    fx.process_f32(rate, controls, &mut left, &mut right);
                } else {
                    fx.process(rate, controls, &mut left, &mut right);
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
                (0.1..limit).contains(&peak) && residual < 1e-6,
                "{} single={single}, {rate} Hz, peak={peak}, residual={residual}",
                d.name
            );
        }
    }
}

#[test]
fn dub_gate_releases_the_filter_and_both_resonators() {
    let controls = [1., 0.5, 1., 1., 0., 1., 1., 0., 1., 1.];
    for d in [&rs_dub_sub::DESCRIPTOR, &rs_dub_center::DESCRIPTOR] {
        check_release(d, &controls, &controls, 12.);
    }
}

#[test]
fn bass_kit_releases_even_when_the_sub_is_raised_after_the_note() {
    let controls = [1., 0., 1., 1.];
    for playing in [controls, [0.5; 4]] {
        check_release(&rs_bass_kit::DESCRIPTOR, &playing, &controls, 16.);
    }
}

#[test]
fn fathom_five_stops_oscillating_after_the_note() {
    for frequency in [0., 0.5, 1.] {
        let controls = [1., 1., frequency, 1.];
        check_release(&rs_fathom_five::DESCRIPTOR, &controls, &controls, 4.);
    }
}

#[test]
fn fathom_five_still_passes_quiet_notes() {
    let mut fx = (rs_fathom_five::DESCRIPTOR.create)();
    let mut left =
        std::array::from_fn::<_, 1024, _>(|i| 0.0001 * (TAU * 75. * i as f64 / 48_000.).sin());
    let mut right = left.map(|x| -x);
    fx.process(48_000., &[1., 0., 0.5, 1.], &mut left, &mut right);
    let peak = left.iter().map(|x| x.abs()).fold(0f64, f64::max);
    assert!(peak > 1e-6 && peak < 1e-4, "peak={peak}");
    assert!(
        left.into_iter()
            .zip(right)
            .all(|(l, r)| (l + r).abs() < 1e-7)
    );
}

#[test]
fn closing_fathom_five_inputs_clears_the_accumulator_and_output_filters() {
    let mut fx = (rs_fathom_five::DESCRIPTOR.create)();
    let mut left = [0.5; 256];
    let mut right = left;
    fx.process(44_100., &[1.; 4], &mut left, &mut right);
    for _ in 0..16 {
        left.fill(0.);
        right.fill(0.);
        fx.process(44_100., &[0., 0., 1., 1.], &mut left, &mut right);
    }
    assert!(left.into_iter().chain(right).all(|x| x == 0.));
}
