//! SoftGateMono · Airwindows (MIT)
use crate::{
    linked::{soft_gate::SoftGate, Mono},
    Descriptor, Parameter,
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
