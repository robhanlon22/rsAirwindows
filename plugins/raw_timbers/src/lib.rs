//! RawTimbers · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::raw_quantizer::{Quantizer, Timbers};

airwindows_dsp::plugin!(stereo, Quantizer<Timbers>, metadata::METADATA);
