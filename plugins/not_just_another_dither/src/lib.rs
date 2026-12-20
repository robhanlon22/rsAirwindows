//! NotJustAnotherDither · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::quantize::{Benford, Quantized};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<Quantized<Benford>, 2, 0b10>,
    metadata::METADATA
);
