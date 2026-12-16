//! DitherMeDiskers · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::raw_quantizer::Shaped;

airwindows_dsp::plugin!(stereo, Shaped<16>, metadata::METADATA);
