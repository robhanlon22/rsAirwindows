//! YNotNotch · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters::{Notch, y::Filter};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<Filter<Notch, false>, 6>,
    metadata::METADATA
);
