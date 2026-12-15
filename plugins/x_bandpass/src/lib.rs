//! XBandpass · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Parameter};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "XBandpass",
    "rsxbap",
    &[
        Parameter::new("Gain", 0.5),
        Parameter::new("Freq", 0.5),
        Parameter::new("Nuke", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

use airwindows_dsp::filters::{
    Bandpass,
    drive::{Shape, XFilter, XTuning},
};

type State = XFilter<Profile>;

#[derive(Default)]
struct Profile;

impl XTuning for Profile {
    type Response = Bandpass;

    fn tune(rate: f64, freq: f32, nuke: f32) -> (f64, Shape) {
        let frequency = (f64::from(freq).powf(4.0) * 20000.0 / rate).max(0.00005);
        (
            frequency,
            Shape::Resonant {
                input: 0.768 + frequency * f64::from(nuke) * 37.0,
                drive: 1.0,
                compensation: frequency.sqrt() * 6.4,
            },
        )
    }
}
