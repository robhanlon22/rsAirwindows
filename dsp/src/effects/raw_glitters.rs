//! RawGlitters · Airwindows (MIT)
use crate::{
    Descriptor, Parameter,
    noise::RESOLUTIONS,
    raw_quantizer::{Glitters, Quantizer},
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Quantizer<Glitters>, _>(
    "RawGlitters",
    "rsragt",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
)
.with_latency(1);
