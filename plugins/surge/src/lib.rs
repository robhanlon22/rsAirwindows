//! Surge · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    linked::{Stereo, surge::Surge},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Stereo<Surge>, _>(
    "Surge",
    "rssrge",
    &[Parameter::new("Surge", 0.0), Parameter::new("Dry/Wet", 1.0)],
);
