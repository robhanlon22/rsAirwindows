//! Pressure6Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    linked::{Mono, pressure::Pressure6},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::mono::<Mono<Pressure6>, _>(
    "Pressure6Mono",
    "rsprm6",
    &[Parameter::new("Compres", 0.0), Parameter::new("Ratio", 1.0)],
);
