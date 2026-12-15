//! SoftGate · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    linked::{Stereo, soft_gate::SoftGate},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Stereo<SoftGate>, _>(
    "SoftGate",
    "rslisg",
    &[
        Parameter::new("Thresh", 0.5),
        Parameter::new("Darken", 0.5),
        Parameter::new("Silence", 0.0),
    ],
);
