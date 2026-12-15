//! Apicolypse · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::convolution::{
    Tap, consoles,
    preamp::{Model, Preamp},
};
use airwindows_dsp::{Descriptor, Parameter};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Preamp<Apicolypse>, _>(
    "Apicolypse",
    "rsapic",
    &[
        Parameter::new("Hardns", 0.7),
        Parameter::new("Persnlty", 0.3333333).linear(0.0, 3.0),
        Parameter::new("Drive", 0.3333333).linear(0.0, 3.0),
        Parameter::new("Output", 1.0),
    ],
);

#[derive(Default)]
struct Apicolypse;

impl Model for Apicolypse {
    const RESPONSE: &'static [Tap] = consoles::PUNCH;
    const SMEAR: f64 = 0.033;

    fn compensate(gain: f64, personality: f64) -> f64 {
        gain * (1.0 - 0.008 * personality)
    }
}
