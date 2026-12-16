//! kCathedral5 · Airwindows (MIT)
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

type State = Reverb<Cathedral>;
struct Cathedral;
impl Room for Cathedral {
    const LENGTHS: [[usize; 6]; 6] = [
        [2392, 710, 35, 396, 2395, 81],
        [20, 2432, 1031, 529, 921, 116],
        [1961, 747, 160, 231, 820, 493],
        [188, 412, 1364, 43, 206, 855],
        [216, 1735, 53, 1468, 1272, 1683],
        [1287, 8, 14, 1552, 88, 914],
    ];
}
