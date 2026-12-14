//! Dynamics3Mono · Airwindows (MIT)
use crate::{
    linked::{dynamics::Dynamics3, Mono},
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<Mono<Dynamics3>, _>(
    "Dynamics3Mono",
    "rsdym3",
    &[
        Parameter::new("Thresh", 1.0),
        Parameter::new("Attack", 0.382),
        Parameter::new("Release", 0.618),
        Parameter::new("Inv/Wet", 1.0),
    ],
);
