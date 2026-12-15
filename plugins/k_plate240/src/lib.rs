//! kPlate240 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    plate::{Modulated, ModulatedTuning},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Modulated<Tuning>, _>(
    "kPlate240",
    "rskplg",
    &[
        Parameter::new("Input", 1.0),
        Parameter::new("Regen", 0.5),
        Parameter::new("DeRez", 1.0),
        Parameter::new("Predlay", 0.0),
        Parameter::new("Wetness", 0.25),
    ],
);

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
