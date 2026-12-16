//! Neverland · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor,
    convolution::{
        Tap, consoles,
        preamp::{Model, Preamp},
    },
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Preamp<Neverland>, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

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
