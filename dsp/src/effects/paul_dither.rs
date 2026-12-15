//! PaulDither · Airwindows (MIT)
use crate::{
    Descriptor, Parameter,
    dither::{Difference, Dithered},
    noise::RESOLUTIONS,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Dithered<Difference<1>>, _>(
    "PaulDither",
    "rspaul",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
);
