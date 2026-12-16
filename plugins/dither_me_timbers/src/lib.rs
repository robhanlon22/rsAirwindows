//! DitherMeTimbers · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::raw_quantizer::Shaped;

airwindows_dsp::plugin!(stereo, Shaped<24>, metadata::METADATA);
