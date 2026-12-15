//! SurgeTideMono · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    linked::{Mono, surge::Tide},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::mono::<Mono<Tide>, _>(
    "SurgeTideMono",
    "rssurm",
    &[
        Parameter::new("Surge Node", 0.5),
        Parameter::new("Surge Rate", 0.3),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
