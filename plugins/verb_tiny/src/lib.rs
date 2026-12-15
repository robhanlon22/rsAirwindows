//! VerbTiny · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Parameter, Precision, reverb};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "VerbTiny",
    "rsvtny",
    &[
        Parameter::new("Replace", 0.5),
        Parameter::new("Derez", 1.0),
        Parameter::new("Filter", 1.0),
        Parameter::new("Wider", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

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
    // The float path uses twice the gain of the original double path.
    fn gain(precision: Precision) -> f64 {
        if precision.is_single() { 0.5 } else { 0.25 }
    }
}
