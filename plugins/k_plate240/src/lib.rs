//! kPlate240 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::plate::{Modulated, ModulatedTuning};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect =
    airwindows_dsp::resample::Ramped<Modulated<Tuning>, 5, airwindows_dsp::reverb::Squared<4>>;

struct Tuning;

impl ModulatedTuning for Tuning {
    const TAIL: [[usize; 5]; 5] = [
        [371, 416, 557, 28, 316],
        [176, 432, 606, 313, 157],
        [567, 54, 40, 467, 573],
        [31, 542, 147, 643, 59],
        [11, 518, 466, 465, 464],
    ];
    const BASS_DELAY: usize = 14000;

    fn regen(curve: f64) -> f64 {
        curve * 5e-05 + 0.00023
    }

    fn blur(regen: f64) -> f64 {
        (1.618 - regen) * 0.25
    }
}
