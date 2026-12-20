//! YNotHighpass · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters::{Highpass, y::Filter};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<Filter<Highpass, false>, 6>,
    metadata::METADATA
);
