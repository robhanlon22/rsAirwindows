//! VerbThic · Airwindows (MIT)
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
    [1439, 3, 259, 578],
    [1562, 1152, 189, 3],
    [9, 101, 34, 638],
    [719, 1154, 38, 530],
];

struct Profile;
type State = reverb::wide::Room<Profile>;

impl reverb::wide::Profile for Profile {
    const LENGTHS: [[usize; 4]; 4] = EARLY;

    fn shape(input: f64) -> f64 {
        let mut sample = input.clamp(-2.032610446872596, 2.032610446872596);
        let square = sample * sample;
        let mut power = sample * square;
        for coefficient in [
            -0.125,
            0.0078125,
            -0.000244140625,
            3.814697265625e-06,
            -2.9802322387695312e-08,
        ] {
            sample += power * coefficient;
            power *= square;
        }
        sample
    }
}
