//! DynamicsMono · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    linked::{Mono, classic::Classic},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::mono::<Mono<Classic>, _>(
    "DynamicsMono",
    "rsdynn",
    &[
        Parameter::new("Comp", 0.0),
        Parameter::new("Speed", 0.5),
        Parameter::new("Gate", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
