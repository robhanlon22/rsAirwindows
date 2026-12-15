//! SoftGate · Airwindows (MIT)
use crate::{
    Descriptor, Parameter,
    linked::{Stereo, soft_gate::SoftGate},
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
