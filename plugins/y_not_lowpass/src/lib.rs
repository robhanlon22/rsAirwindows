//! YNotLowpass · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters::{Lowpass, y::Filter};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<Filter<Lowpass, false>, 6>,
    metadata::METADATA
);
