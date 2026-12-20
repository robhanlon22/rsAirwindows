//! VerbTiny · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::reverb;

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::resample::Ramped<State, 5, airwindows_dsp::resample::Linear<4>>;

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
