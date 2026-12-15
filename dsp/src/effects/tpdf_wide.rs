//! TPDFWide · Airwindows (MIT)
use crate::{
    Descriptor, Parameter,
    dither::{Dithered, Triangular, Wide},
    noise::RESOLUTIONS,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Dithered<Wide<Triangular>>, _>(
    "TPDFWide",
    "rstpdw",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
);
