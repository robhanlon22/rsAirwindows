//! Crystal · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::convolution::{
    Tap, consoles,
    preamp::{Model, Preamp},
};

airwindows_dsp::plugin!(stereo, Preamp<Crystal>, metadata::METADATA);

#[derive(Default)]
struct Crystal;

impl Model for Crystal {
    const RESPONSE: &'static [Tap] = consoles::CRYSTAL;
    const SMEAR: f64 = 0.022;
    const FEEDBACK: bool = false;

    fn personality(control: f64) -> f64 {
        control
    }

    fn compensate(gain: f64, personality: f64) -> f64 {
        gain * (1.0 - 0.1695 * personality)
    }
}
