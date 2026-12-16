//! kPlate140 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor,
    plate::{Modulated, ModulatedTuning},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Modulated<Tuning>, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

struct Tuning;

impl ModulatedTuning for Tuning {
    const TAIL: [[usize; 5]; 5] = [
        [466, 233, 747, 70, 776],
        [719, 130, 511, 148, 84],
        [787, 124, 72, 667, 773],
        [29, 710, 309, 773, 487],
        [11, 73, 756, 627, 328],
    ];
    const BASS_DELAY: usize = 16000;

    fn regen(curve: f64) -> f64 {
        curve * 0.0001 + 0.000195
    }

    fn blur(regen: f64) -> f64 {
        (1.0 - regen) * 0.5
    }
}
