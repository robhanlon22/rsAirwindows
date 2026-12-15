//! Neverland · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::convolution::{
    Tap, consoles,
    preamp::{Model, Preamp},
};
use airwindows_dsp::{Descriptor, Parameter};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Preamp<Neverland>, _>(
    "Neverland",
    "rsneve",
    &[
        Parameter::new("Hardns", 0.74),
        Parameter::new("Persnlty", 0.3333333).linear(0.0, 3.0),
        Parameter::new("Drive", 0.3333333).linear(0.0, 3.0),
        Parameter::new("Output", 1.0),
    ],
);

#[derive(Default)]
struct Neverland;

impl Model for Neverland {
    const RESPONSE: &'static [Tap] = consoles::LUSH;
    const SATURATE_FIRST: bool = true;
    const SMEAR: f64 = 0.034;

    fn personality(control: f64) -> f64 {
        control * 3.0 * 0.788
    }

    fn compensate(gain: f64, personality: f64) -> f64 {
        gain / (1.0 + 0.2 * personality)
    }
}
