//! PyewacketMono · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    linked::{Mono, pyewacket::Pyewacket},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::mono::<Mono<Pyewacket>, _>(
    "PyewacketMono",
    "rspyem",
    &[
        Parameter::new("Input Gain", 0.5).linear(-12.0, 12.0),
        Parameter::new("Release", 0.5),
        Parameter::new("Output Gain", 0.5).linear(-12.0, 12.0),
    ],
);
