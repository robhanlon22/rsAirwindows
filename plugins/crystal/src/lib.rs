//! Crystal · Airwindows (MIT)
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
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Preamp<Crystal>, _>(metadata::METADATA);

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
