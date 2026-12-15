//! TPDFDither · Airwindows (MIT)
use crate::{
    Descriptor, Parameter,
    dither::{Dithered, Triangular},
    noise::RESOLUTIONS,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Dithered<Triangular>, _>(
    "TPDFDither",
    "rstpdf",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
);
