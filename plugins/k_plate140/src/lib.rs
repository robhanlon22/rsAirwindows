//! kPlate140 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::plate::{Modulated, ModulatedTuning};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect =
    airwindows_dsp::resample::Ramped<Modulated<Tuning>, 5, airwindows_dsp::reverb::Squared<4>>;

struct Tuning;

impl ModulatedTuning for Tuning {
    const TAIL: [[usize; 5]; 5] = [
        [466, 233, 747, 70, 776],
        [719, 130, 511, 148, 84],
        [787, 124, 72, 667, 773],
        [29, 710, 309, 773, 487],
        [11, 73, 756, 627, 328],
    ];
    const BASS_DELAY: usize = 16000;

    fn regen(curve: f64) -> f64 {
        curve * 0.0001 + 0.000195
    }

    fn blur(regen: f64) -> f64 {
        (1.0 - regen) * 0.5
    }
}

#[test]
fn a_polarity_reversal_at_full_regen_cannot_hold_the_plate_off_center() {
    use airwindows_dsp::{Kernel, Precision};
    let mut plate = Modulated::<Tuning>::default();
    for block in 0..208 {
        let input = match block {
            0..8 => -0.125,
            8..16 => 0.5,
            _ => 0.0,
        };
        let mut l = [input; 1024];
        let mut r = [-input; 1024];
        let regen = if block < 8 { 0. } else { 1. };
        plate.render(
            Precision::Double,
            44_100.,
            &[1., regen, 1., 0., 1.],
            &mut l,
            &mut r,
        );
        if block >= 192 {
            assert!(l.into_iter().chain(r).all(|x| x.abs() < 0.1));
        }
    }
}
