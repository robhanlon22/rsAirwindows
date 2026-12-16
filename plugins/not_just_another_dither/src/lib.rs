//! NotJustAnotherDither · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::quantize::{Benford, Quantized};

airwindows_dsp::plugin!(stereo, Quantized<Benford>, metadata::METADATA);
