//! TPDFWide · Airwindows (MIT)
use crate::{
    dither::{Dithered, Triangular, Wide},
    noise::RESOLUTIONS,
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Dithered<Wide<Triangular>>, _>(
    "TPDFWide",
    "rstpdw",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
);
