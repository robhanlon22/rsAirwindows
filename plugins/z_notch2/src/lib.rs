//! ZNotch2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::filters::{
    Notch,
    z::{Filter, Tuning},
};
use airwindows_dsp::{Descriptor, Parameter};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Filter<Profile>, _>(
    "ZNotch2",
    "rsznou",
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
    type Response = Notch;

    const RESONANCE: f64 = 0.6180339887498949;

    fn frequency(control: f64, rate: f64) -> f64 {
        f64::powf(control, 3.0) * 4700.0 / rate + 0.0009963
    }

    fn clip_factor(control: f64) -> f64 {
        0.91 - (1.0 - control) * 0.15
    }
}
