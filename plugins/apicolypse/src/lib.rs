//! Apicolypse · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::convolution::{
    Tap, consoles,
    preamp::{Model, Preamp},
};

airwindows_dsp::plugin!(stereo, Preamp<Apicolypse>, metadata::METADATA);

#[derive(Default)]
struct Apicolypse;

impl Model for Apicolypse {
    const RESPONSE: &'static [Tap] = consoles::PUNCH;
    const SMEAR: f64 = 0.033;

    fn compensate(gain: f64, personality: f64) -> f64 {
        gain * (1.0 - 0.008 * personality)
    }
}
