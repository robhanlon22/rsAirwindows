//! XLowpass · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Parameter};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "XLowpass",
    "rsxlop",
    &[
        Parameter::new("Gain", 0.5),
        Parameter::new("Freq", 1.0),
        Parameter::new("Nuke", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

use airwindows_dsp::filters::{
    Lowpass,
    drive::{Shape, XFilter, XTuning},
};

type State = XFilter<Profile>;

#[derive(Default)]
struct Profile;

impl XTuning for Profile {
    type Response = Lowpass;
    const EXACT_SILENCE: bool = true;

    fn tune(rate: f64, freq: f32, nuke: f32) -> (f64, Shape) {
        let frequency = (f64::from(freq).powf(2.0) * 20000.0 / rate).max(0.001);
        (
            frequency,
            Shape::Resonant {
                input: 1.0,
                drive: 1.0 + frequency * frequency * f64::from(nuke) * 32.0,
                compensation: frequency.sqrt() * 6.4,
            },
        )
    }
}
