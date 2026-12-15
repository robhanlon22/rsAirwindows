//! Pressure4Mono · Airwindows (MIT)
use crate::{
    Descriptor, Parameter,
    linked::{Mono, pressure::Pressure4},
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<Mono<Pressure4>, _>(
    "Pressure4Mono",
    "rsprsm",
    &[
        Parameter::new("Pressure", 0.0),
        Parameter::new("Speed", 0.2),
        Parameter::new("Mewiness", 1.0).linear(-1.0, 1.0),
        Parameter::new("Output Gain", 1.0),
    ],
);
