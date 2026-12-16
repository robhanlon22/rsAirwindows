//! kStation · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor,
    reverb::{Reverb, Room},
};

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

type State = Reverb<Station>;
struct Station;
impl Room for Station {
    const LENGTHS: [[usize; 6]; 6] = [
        [118, 27, 38, 139, 750, 32],
        [285, 36, 206, 517, 72, 650],
        [43, 59, 816, 787, 73, 91],
        [34, 9, 656, 445, 6, 47],
        [91, 48, 91, 8, 636, 41],
        [432, 30, 293, 7, 115, 624],
    ];
    const REGEN_EXPONENT: f64 = 2.0;
}
