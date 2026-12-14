//! SoftGate · Airwindows (MIT)
use crate::{
    linked::{soft_gate::SoftGate, Stereo},
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Stereo<SoftGate>, _>(
    "SoftGate",
    "rslisg",
    &[
        Parameter::new("Thresh", 0.5),
        Parameter::new("Darken", 0.5),
        Parameter::new("Silence", 0.0),
    ],
);
