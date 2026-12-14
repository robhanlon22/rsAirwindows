//! Pressure6Mono · Airwindows (MIT)
use crate::{
    linked::{pressure::Pressure6, Mono},
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<Mono<Pressure6>, _>(
    "Pressure6Mono",
    "rsprm6",
    &[Parameter::new("Compres", 0.0), Parameter::new("Ratio", 1.0)],
);
