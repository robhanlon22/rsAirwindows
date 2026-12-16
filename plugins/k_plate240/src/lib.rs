//! kPlate240 · Airwindows (MIT)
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
        [371, 416, 557, 28, 316],
        [176, 432, 606, 313, 157],
        [567, 54, 40, 467, 573],
        [31, 542, 147, 643, 59],
        [11, 518, 466, 465, 464],
    ];
    const BASS_DELAY: usize = 14000;

    fn regen(curve: f64) -> f64 {
        curve * 5e-05 + 0.00023
    }

    fn blur(regen: f64) -> f64 {
        (1.618 - regen) * 0.25
    }
}
