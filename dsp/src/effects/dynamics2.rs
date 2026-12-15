//! Dynamics2 · Airwindows (MIT)
use crate::{
    Descriptor, Parameter,
    linked::{Stereo, dynamics::Dynamics2},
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
