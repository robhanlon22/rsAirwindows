//! ZHighpass2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::filters::{
    Highpass,
    z::{Filter, Tuning},
};
use airwindows_dsp::{Descriptor, Parameter};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Filter<Profile>, _>(
    "ZHighpass2",
    "rszhiq",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Freq", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Poles", 0.5),
    ],
);

#[derive(Default)]
struct Profile;

impl Tuning for Profile {
    type Response = Highpass;

    const RESONANCE: f64 = 1.0;

    fn frequency(control: f64, rate: f64) -> f64 {
        f64::powf(control, 4.0) * 9500.0 / rate + 0.00076
    }

    fn clip_factor(_: f64) -> f64 {
        1.0
    }
}
