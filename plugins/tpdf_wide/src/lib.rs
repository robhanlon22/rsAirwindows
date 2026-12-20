//! TPDFWide · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::dither::{Dithered, Triangular, Wide};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<Dithered<Wide<Triangular>>, 2, 0b10>,
    metadata::METADATA
);
