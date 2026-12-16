//! Cider · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::convolution::{
    Tap, consoles,
    preamp::{Model, Preamp},
};

airwindows_dsp::plugin!(stereo, Preamp<Cider>, metadata::METADATA);

#[derive(Default)]
struct Cider;

impl Model for Cider {
    const RESPONSE: &'static [Tap] = consoles::DARK;
    const SMEAR: f64 = 0.057;

    fn compensate(gain: f64, personality: f64) -> f64 {
        gain * (1.0 - 0.216 * personality)
    }
}
