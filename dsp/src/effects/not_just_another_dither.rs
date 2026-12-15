//! NotJustAnotherDither · Airwindows (MIT)
use crate::{
    Descriptor, Parameter,
    noise::RESOLUTIONS,
    quantize::{Benford, Quantized},
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Quantized<Benford>, _>(
    "NotJustAnotherDither",
    "rsnjad",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
);
