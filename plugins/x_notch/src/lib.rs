//! XNotch · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Parameter};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "XNotch",
    "rsxnot",
    &[
        Parameter::new("Gain", 0.5),
        Parameter::new("Freq", 1.0),
        Parameter::new("Nuke", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

use airwindows_dsp::filters::{
    Notch,
    drive::{Shape, XFilter, XTuning},
};

type State = XFilter<Profile>;

#[derive(Default)]
struct Profile;

impl XTuning for Profile {
    type Response = Notch;

    fn tune(rate: f64, freq: f32, nuke: f32) -> (f64, Shape) {
        let frequency = (f64::from(freq).powf(3.0) * 20000.0 / rate).max(0.0003);
        (
            frequency,
            Shape::Notch(1.0 + f64::from(nuke).powf(3.0) * 2.0),
        )
    }
}
