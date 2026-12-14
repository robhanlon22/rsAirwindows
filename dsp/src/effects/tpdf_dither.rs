//! TPDFDither · Airwindows (MIT)
use crate::{
    dither::{Dithered, Triangular},
    noise::RESOLUTIONS,
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Dithered<Triangular>, _>(
    "TPDFDither",
    "rstpdf",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
);
