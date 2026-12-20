//! YNotBandpass · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters::{Bandpass, y::Filter};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<Filter<Bandpass, false>, 6>,
    metadata::METADATA
);
