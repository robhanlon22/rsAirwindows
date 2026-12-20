//! TPDFDither · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::dither::{Dithered, Triangular};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<Dithered<Triangular>, 2, 0b10>,
    metadata::METADATA
);
