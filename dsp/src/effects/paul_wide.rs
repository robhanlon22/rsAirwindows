//! PaulWide · Airwindows (MIT)
use crate::{
    dither::{Dithered, HighPass, Wide},
    noise::RESOLUTIONS,
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Dithered<Wide<HighPass>>, _>(
    "PaulWide",
    "rspauw",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
);
