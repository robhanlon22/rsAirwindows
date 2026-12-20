//! OrbitKick · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Stereo, orbit_kick::OrbitKick};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Calibrated<Stereo<OrbitKick>, 6, OrbitKick>,
        6,
        0b100000,
    >,
    metadata::METADATA
);
