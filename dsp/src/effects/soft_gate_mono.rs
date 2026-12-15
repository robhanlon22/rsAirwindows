//! SoftGateMono · Airwindows (MIT)
use crate::{
    Descriptor, Parameter,
    linked::{Mono, soft_gate::SoftGate},
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<Mono<SoftGate>, _>(
    "SoftGateMono",
    "rslisf",
    &[
        Parameter::new("Bright Threshold", 0.5),
        Parameter::new("Darken Speed", 0.5),
        Parameter::new("Base Silence", 0.0),
    ],
);
