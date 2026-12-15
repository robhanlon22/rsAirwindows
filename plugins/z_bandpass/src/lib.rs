//! ZBandpass · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Parameter};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ZBandpass",
    "rszbap",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Freq", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Poles", 0.5),
    ],
);

use airwindows_dsp::filters::{
    Bandpass,
    drive::{ZFilter, ZTuning},
};

type State = ZFilter<Profile>;

#[derive(Default)]
struct Profile;

impl ZTuning for Profile {
    type Response = Bandpass;

    const RESONANCE: f64 = 0.314;
    const SCALE_FIRST: bool = false;
    fn cutoff_and_clip(rate: f64, freq: f64) -> (f64, f64) {
        (
            freq.powf(4.0) * 14300.0 / rate + 0.00079,
            1.0 - (1.0 - freq) * 0.304,
        )
    }
}
