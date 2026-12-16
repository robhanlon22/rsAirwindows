//! VerbTiny · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, reverb};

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

const EARLY: [[usize; 4]; 4] = [
    [136, 52, 53, 1261],
    [209, 473, 549, 29],
    [92, 1137, 1406, 994],
    [1314, 191, 1263, 103],
];

struct Profile;
type State = reverb::wide::Room<Profile>;

impl reverb::wide::Profile for Profile {
    const LENGTHS: [[usize; 4]; 4] = EARLY;
}
