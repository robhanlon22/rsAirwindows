//! SoftGateMono · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    linked::{Mono, soft_gate::SoftGate},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::mono::<Mono<SoftGate>, _>(
    "SoftGateMono",
    "rslisf",
    &[
        Parameter::new("Bright Threshold", 0.5),
        Parameter::new("Darken Speed", 0.5),
        Parameter::new("Base Silence", 0.0),
    ],
);
