//! Dynamics3 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    linked::{Stereo, dynamics::Dynamics3},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Stereo<Dynamics3>, _>(
    "Dynamics3",
    "rsdyn3",
    &[
        Parameter::new("Thresh", 1.0),
        Parameter::new("Attack", 0.382),
        Parameter::new("Release", 0.618),
        Parameter::new("Inv/Wet", 1.0),
    ],
);
