//! RawTimbers · Airwindows (MIT)
use crate::{
    Descriptor, Parameter,
    noise::RESOLUTIONS,
    raw_quantizer::{Quantizer, Timbers},
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Quantizer<Timbers>, _>(
    "RawTimbers",
    "rsratb",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
)
.with_latency(1);
