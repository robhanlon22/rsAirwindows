//! ZBandpass2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor,
    filters::{
        Bandpass,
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
    type Response = Bandpass;

    const RESONANCE: f64 = 0.314;

    fn frequency(control: f64, rate: f64) -> f64 {
        f64::powf(control, 4.0) * 14300.0 / rate + 0.00079
    }

    fn clip_factor(control: f64) -> f64 {
        1.0 - (1.0 - control) * 0.304
    }
}
