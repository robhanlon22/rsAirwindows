//! curve · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor,
    linked::{Stereo, curve::Curve},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Stereo<Curve>, _>("curve", "rscurv", &[]);
