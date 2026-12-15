//! SurgeTide · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    linked::{Stereo, surge::Tide},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Stereo<Tide>, _>(
    "SurgeTide",
    "rssurg",
    &[
        Parameter::new("SurgeNode", 0.5),
        Parameter::new("SurgeRate", 0.3),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
