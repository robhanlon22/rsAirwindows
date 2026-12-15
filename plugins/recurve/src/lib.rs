//! Recurve · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor,
    linked::{Stereo, curve::Recurve},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<Stereo<Recurve>, _>("Recurve", "rsrecr", &[]);
