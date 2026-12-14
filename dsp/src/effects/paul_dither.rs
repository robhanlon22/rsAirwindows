//! PaulDither · Airwindows (MIT)
use crate::{
    dither::{Difference, Dithered},
    noise::RESOLUTIONS,
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Dithered<Difference<1>>, _>(
    "PaulDither",
    "rspaul",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
);
