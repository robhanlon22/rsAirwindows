//! Dynamics2Mono · Airwindows (MIT)
use crate::{
    Descriptor, Parameter,
    linked::{Mono, dynamics::Dynamics2},
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<Mono<Dynamics2>, _>(
    "Dynamics2Mono",
    "rsdym2",
    &[
        Parameter::new("Thresh", 1.0),
        Parameter::new("Attack", 0.5),
        Parameter::new("Release", 0.5),
        Parameter::new("Gate", 0.0),
    ],
);
