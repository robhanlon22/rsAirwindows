//! RawGlitters · Airwindows (MIT)
use crate::{noise::RESOLUTIONS, raw_quantizer::Quantizer, Descriptor, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Quantizer<true>, _>(
    "RawGlitters",
    "rsragt",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
)
.with_latency(1);
