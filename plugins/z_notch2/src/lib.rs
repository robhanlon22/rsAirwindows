//! ZNotch2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor,
    filters::{
        Notch,
        z::{Filter, Tuning},
    },
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Filter<Profile>, _>(metadata::METADATA);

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
struct Profile;

impl Tuning for Profile {
    type Response = Notch;

    const RESONANCE: f64 = 0.6180339887498949;

    fn frequency(control: f64, rate: f64) -> f64 {
        f64::powf(control, 3.0) * 4700.0 / rate + 0.0009963
    }

    fn clip_factor(control: f64) -> f64 {
        0.91 - (1.0 - control) * 0.15
    }
}
