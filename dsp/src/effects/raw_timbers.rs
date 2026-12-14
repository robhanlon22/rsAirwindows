//! RawTimbers · Airwindows (MIT)
use crate::{
    noise::RESOLUTIONS,
    raw_quantizer::{Quantizer, Timbers},
    Descriptor, Parameter,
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
