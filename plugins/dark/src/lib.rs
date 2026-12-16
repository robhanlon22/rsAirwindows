//! Dark · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::quantize::{Dark32, Quantized};

airwindows_dsp::plugin!(stereo, Quantized<Dark32>, metadata::METADATA);
