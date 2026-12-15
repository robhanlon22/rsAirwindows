//! ZNotch · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Parameter};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ZNotch",
    "rsznot",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Freq", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Poles", 0.5),
    ],
);

use airwindows_dsp::filters::{
    Notch,
    drive::{ZFilter, ZTuning},
};

type State = ZFilter<Profile>;

#[derive(Default)]
struct Profile;

impl ZTuning for Profile {
    type Response = Notch;

    const RESONANCE: f64 = 0.6180339887498949;

    fn cutoff_and_clip(rate: f64, freq: f64) -> (f64, f64) {
        (
            freq.powf(3.0) * 4700.0 / rate + 0.0009963,
            0.91 - (1.0 - freq) * 0.15,
        )
    }
}
