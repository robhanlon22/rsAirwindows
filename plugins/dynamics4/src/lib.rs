//! Dynamics4 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Stereo, dynamics::Dynamics4};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<Stereo<Dynamics4>, 4, 0b11>,
    metadata::METADATA
);
