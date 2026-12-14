//! Dynamics2 · Airwindows (MIT)
use crate::{
    linked::{dynamics::Dynamics2, Stereo},
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Stereo<Dynamics2>, _>(
    "Dynamics2",
    "rsdyn2",
    &[
        Parameter::new("Thresh", 1.0),
        Parameter::new("Attack", 0.5),
        Parameter::new("Release", 0.5),
        Parameter::new("Gate", 0.0),
    ],
);
