//! Surge · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Stereo, surge::Surge};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<Stereo<Surge>, 2>,
    metadata::METADATA
);
