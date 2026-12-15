//! RawGlitters · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    noise::RESOLUTIONS,
    raw_quantizer::{Glitters, Quantizer},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Quantizer<Glitters>, _>(
    "RawGlitters",
    "rsragt",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
)
.with_latency(1);
