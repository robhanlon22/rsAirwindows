//! TPDFDither · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::dither::{Dithered, Triangular};

airwindows_dsp::plugin!(stereo, Dithered<Triangular>, metadata::METADATA);
