//! Pressure6 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    linked::{Stereo, pressure::Pressure6},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Stereo<Pressure6>, _>(
    "Pressure6",
    "rsprs6",
    &[Parameter::new("Compres", 0.0), Parameter::new("Ratio", 1.0)],
);
