//! Dynamics4Mono · Airwindows (MIT)
use crate::{
    linked::{dynamics::Dynamics4, Mono},
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<Mono<Dynamics4>, _>(
    "Dynamics4Mono",
    "rsdym4",
    &[
        Parameter::new("Drive", 0.1),
        Parameter::new("Comp", 0.0),
        Parameter::new("Attack", 0.382),
        Parameter::new("Release", 0.618),
    ],
);
