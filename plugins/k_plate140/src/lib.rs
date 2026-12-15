//! kPlate140 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    plate::{Modulated, ModulatedTuning},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Modulated<Tuning>, _>(
    "kPlate140",
    "rskpls",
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
