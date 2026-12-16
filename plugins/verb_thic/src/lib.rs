//! VerbThic · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{console::purest, reverb};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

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
        purest::saturate(input)
    }
}
