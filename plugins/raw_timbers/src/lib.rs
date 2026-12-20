//! RawTimbers · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::raw_quantizer::{Quantizer, Timbers};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<Quantizer<Timbers>, 2, 0b10>,
    metadata::METADATA
);
