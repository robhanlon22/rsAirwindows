//! Pressure6 · Airwindows (MIT)
use crate::{
    linked::{pressure::Pressure6, Stereo},
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Stereo<Pressure6>, _>(
    "Pressure6",
    "rsprs6",
    &[Parameter::new("Compres", 0.0), Parameter::new("Ratio", 1.0)],
);
