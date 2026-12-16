//! ZBandpass · Airwindows (MIT)
#![forbid(unsafe_code)]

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
    Bandpass,
    drive::{ZFilter, ZTuning},
};

type State = ZFilter<Profile>;

#[derive(Default)]
struct Profile;

impl ZTuning for Profile {
    type Response = Bandpass;

    const RESONANCE: f64 = 0.314;
    const SCALE_FIRST: bool = false;
    fn cutoff_and_clip(rate: f64, freq: f64) -> (f64, f64) {
        (
            freq.powf(4.0) * 14300.0 / rate + 0.00079,
            1.0 - (1.0 - freq) * 0.304,
        )
    }
}
