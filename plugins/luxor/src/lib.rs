//! Luxor · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::convolution::{
    Tap, consoles,
    preamp::{Model, Preamp},
};

airwindows_dsp::plugin!(stereo, Preamp<Luxor>, metadata::METADATA);

#[derive(Default)]
struct Luxor;

impl Model for Luxor {
    const RESPONSE: &'static [Tap] = consoles::TUBE;
    const SMEAR: f64 = 0.031;

    fn compensate(gain: f64, personality: f64) -> f64 {
        gain * (1.0 + 0.1935 * personality)
    }
}
