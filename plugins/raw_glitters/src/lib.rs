//! RawGlitters · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::raw_quantizer::{Glitters, Quantizer};

airwindows_dsp::plugin!(stereo, Quantizer<Glitters>, metadata::METADATA);
