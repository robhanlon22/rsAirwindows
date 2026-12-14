//! Dynamics3 · Airwindows (MIT)
use crate::{
    linked::{dynamics::Dynamics3, Stereo},
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Stereo<Dynamics3>, _>(
    "Dynamics3",
    "rsdyn3",
    &[
        Parameter::new("Thresh", 1.0),
        Parameter::new("Attack", 0.382),
        Parameter::new("Release", 0.618),
        Parameter::new("Inv/Wet", 1.0),
    ],
);
