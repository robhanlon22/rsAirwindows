//! ZHighpass · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{Descriptor, Parameter};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ZHighpass",
    "rszhip",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Freq", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Poles", 0.5),
    ],
);

use airwindows_dsp::filters::{
    Highpass,
    drive::{ZFilter, ZTuning},
};

type State = ZFilter<Profile>;

#[derive(Default)]
struct Profile;

impl ZTuning for Profile {
    type Response = Highpass;

    const RESONANCE: f64 = 1.0;
    const OUTPUT_FILTER: (f64, f64) = (15160.0, 0.7071);
    fn saturate(x: f64) -> f64 {
        x - x * x * x * x.abs() * 0.1768
    }
    fn cutoff_and_clip(rate: f64, freq: f64) -> (f64, f64) {
        (freq.powf(4.0) * 9500.0 / rate + 0.00076, 1.0)
    }
}
