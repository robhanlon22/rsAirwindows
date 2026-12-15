//! Pressure6Mono · Airwindows (MIT)
use crate::{
    Descriptor, Parameter,
    linked::{Mono, pressure::Pressure6},
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<Mono<Pressure6>, _>(
    "Pressure6Mono",
    "rsprm6",
    &[Parameter::new("Compres", 0.0), Parameter::new("Ratio", 1.0)],
);
