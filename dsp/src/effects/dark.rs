//! Dark · Airwindows (MIT)
use crate::{
    noise::RESOLUTIONS,
    quantize::{Dark32, Quantized},
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Quantized<Dark32>, _>(
    "Dark",
    "rsdark",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
);
