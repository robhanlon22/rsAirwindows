//! kAlienSpaceship · Airwindows (MIT)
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

type State = Reverb<Spaceship>;
struct Spaceship;
impl Room for Spaceship {
    const LENGTHS: [[usize; 6]; 6] = [
        [1498, 82, 631, 762, 1241, 79],
        [821, 1315, 2261, 2029, 108, 2712],
        [305, 671, 13, 913, 1999, 600],
        [826, 3376, 969, 2639, 915, 1173],
        [1345, 4370, 4367, 2549, 227, 696],
        [1332, 1503, 627, 322, 451, 2706],
    ];
    const FILTER_EARLY: bool = true;
}
