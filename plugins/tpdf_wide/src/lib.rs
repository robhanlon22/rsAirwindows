//! TPDFWide · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::dither::{Dithered, Triangular, Wide};

airwindows_dsp::plugin!(stereo, Dithered<Wide<Triangular>>, metadata::METADATA);
