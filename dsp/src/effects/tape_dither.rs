//! TapeDither · Airwindows (MIT)
use crate::{
    dither::{Difference, Dithered},
    noise::RESOLUTIONS,
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Dithered<Difference<4>>, _>(
    "TapeDither",
    "rstdth",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
);
