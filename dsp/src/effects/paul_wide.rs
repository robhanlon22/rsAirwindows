//! PaulWide · Airwindows (MIT)
use crate::{
    Descriptor, Parameter,
    dither::{Dithered, HighPass, Wide},
    noise::RESOLUTIONS,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Dithered<Wide<HighPass>>, _>(
    "PaulWide",
    "rspauw",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
);
