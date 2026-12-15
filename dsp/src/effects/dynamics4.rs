//! Dynamics4 · Airwindows (MIT)
use crate::{
    Descriptor, Parameter,
    linked::{Stereo, dynamics::Dynamics4},
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Stereo<Dynamics4>, _>(
    "Dynamics4",
    "rsdyn4",
    &[
        Parameter::new("Drive", 0.1),
        Parameter::new("Comp", 0.0),
        Parameter::new("Attack", 0.382),
        Parameter::new("Release", 0.618),
    ],
);
