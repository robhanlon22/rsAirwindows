//! PaulWide · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::dither::{Dithered, HighPass, Wide};

airwindows_dsp::plugin!(stereo, Dithered<Wide<HighPass>>, metadata::METADATA);
