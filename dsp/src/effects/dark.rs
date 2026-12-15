//! Dark · Airwindows (MIT)
use crate::{
    Descriptor, Parameter,
    noise::RESOLUTIONS,
    quantize::{Dark32, Quantized},
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Quantized<Dark32>, _>(
    "Dark",
    "rsdark",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
);
