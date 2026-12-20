//! PaulWide · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::dither::{Dithered, HighPass, Wide};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<Dithered<Wide<HighPass>>, 2, 0b10>,
    metadata::METADATA
);
