//! ZHighpass · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

mod metadata;

use airwindows_dsp::Descriptor;

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

use airwindows_dsp::filters::{
    Highpass,
    drive::{ZFilter, ZTuning},
};

type State = ZFilter<Profile>;

#[derive(Default)]
struct Profile;

impl ZTuning for Profile {
    type Response = Highpass;

    const RESONANCE: f64 = 1.0;
    const OUTPUT_FILTER: (f64, f64) = (15160.0, 0.7071);
    fn saturate(x: f64) -> f64 {
        x - x * x * x * x.abs() * 0.1768
    }
    fn cutoff_and_clip(rate: f64, freq: f64) -> (f64, f64) {
        (freq.powf(4.0) * 9500.0 / rate + 0.00076, 1.0)
    }
}
