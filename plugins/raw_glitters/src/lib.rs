//! RawGlitters · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::raw_quantizer::{Glitters, Quantizer};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<Quantizer<Glitters>, 2, 0b10>,
    metadata::METADATA
);
