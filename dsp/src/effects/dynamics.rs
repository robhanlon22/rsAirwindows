//! Dynamics · Airwindows (MIT)
use crate::{
    linked::{classic::Classic, Stereo},
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Stereo<Classic>, _>(
    "Dynamics",
    "rsdynm",
    &[
        Parameter::new("Comp", 0.0),
        Parameter::new("Speed", 0.5),
        Parameter::new("Gate", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
