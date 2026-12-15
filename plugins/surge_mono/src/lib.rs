//! SurgeMono · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    linked::{Mono, surge::Surge},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::mono::<Mono<Surge>, _>(
    "SurgeMono",
    "rssrgm",
    &[Parameter::new("Surge", 0.0), Parameter::new("Dry/Wet", 1.0)],
);
