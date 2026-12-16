//! Calibre · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::convolution::{
    Tap, consoles,
    preamp::{Model, Preamp},
};

airwindows_dsp::plugin!(stereo, Preamp<Calibre>, metadata::METADATA);

#[derive(Default)]
struct Calibre;

impl Model for Calibre {
    const RESPONSE: &'static [Tap] = consoles::STEEL;
    const SMEAR: f64 = 0.042;

    fn compensate(gain: f64, personality: f64) -> f64 {
        gain * (1.0 + 0.1935 * personality)
    }
}
