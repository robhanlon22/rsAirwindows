//! TapeDither · Airwindows (MIT)
use crate::{
    Descriptor, Parameter,
    dither::{Difference, Dithered},
    noise::RESOLUTIONS,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Dithered<Difference<4>>, _>(
    "TapeDither",
    "rstdth",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
);
