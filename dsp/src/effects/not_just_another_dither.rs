//! NotJustAnotherDither · Airwindows (MIT)
use crate::{
    noise::RESOLUTIONS,
    quantize::{Benford, Quantized},
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Quantized<Benford>, _>(
    "NotJustAnotherDither",
    "rsnjad",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
);
