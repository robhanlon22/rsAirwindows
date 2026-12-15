//! Dynamics2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    linked::{Stereo, dynamics::Dynamics2},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Stereo<Dynamics2>, _>(
    "Dynamics2",
    "rsdyn2",
    &[
        Parameter::new("Thresh", 1.0),
        Parameter::new("Attack", 0.5),
        Parameter::new("Release", 0.5),
        Parameter::new("Gate", 0.0),
    ],
);
