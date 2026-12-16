//! Neverland · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::convolution::{
    Tap, consoles,
    preamp::{Model, Preamp},
};

airwindows_dsp::plugin!(stereo, Preamp<Neverland>, metadata::METADATA);

#[derive(Default)]
struct Neverland;

impl Model for Neverland {
    const RESPONSE: &'static [Tap] = consoles::LUSH;
    const SATURATE_FIRST: bool = true;
    const SMEAR: f64 = 0.034;

    fn personality(control: f64) -> f64 {
        control * 3.0 * 0.788
    }

    fn compensate(gain: f64, personality: f64) -> f64 {
        gain / (1.0 + 0.2 * personality)
    }
}
