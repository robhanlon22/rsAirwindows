//! Dynamics2Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    linked::{Mono, dynamics::Dynamics2},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::mono::<Mono<Dynamics2>, _>(
    "Dynamics2Mono",
    "rsdym2",
    &[
        Parameter::new("Thresh", 1.0),
        Parameter::new("Attack", 0.5),
        Parameter::new("Release", 0.5),
        Parameter::new("Gate", 0.0),
    ],
);
