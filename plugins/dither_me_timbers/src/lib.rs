//! DitherMeTimbers · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, raw_quantizer::Shaped};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<Shaped<24>, _>("DitherMeTimbers", "rsdmtb", &[]).with_latency(1);
