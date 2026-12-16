//! Precious · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::convolution::{
    Tap, consoles,
    preamp::{Model, Preamp},
};

airwindows_dsp::plugin!(stereo, Preamp<Precious>, metadata::METADATA);

#[derive(Default)]
struct Precious;

impl Model for Precious {
    const RESPONSE: &'static [Tap] = consoles::HOLO;
    const SMEAR: f64 = 0.017;

    fn compensate(gain: f64, personality: f64) -> f64 {
        gain * (1.0 - 0.2095 * personality)
    }
}
