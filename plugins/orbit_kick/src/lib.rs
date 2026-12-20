//! OrbitKick · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Stereo, orbit_kick::OrbitKick};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<Stereo<OrbitKick>, 6, 0b100000>,
    metadata::METADATA
);
