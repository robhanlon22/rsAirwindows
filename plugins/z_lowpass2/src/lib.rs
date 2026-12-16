//! ZLowpass2 · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

mod metadata;

use airwindows_dsp::{
    Descriptor,
    filters::{
        Lowpass,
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
    type Response = Lowpass;

    const RESONANCE: f64 = 0.7071;

    fn frequency(control: f64, rate: f64) -> f64 {
        f64::powf(control, 3.0) * 18930.0 / rate + 0.00162
    }

    fn clip_factor(control: f64) -> f64 {
        1.212 - (1.0 - control) * 0.496
    }
}
