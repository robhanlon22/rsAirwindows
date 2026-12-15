//! Pop3 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    linked::{Stereo, pop::Pop},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Stereo<Pop>, _>(
    "Pop3",
    "rspopf",
    &[
        Parameter::new("Thresld", 1.0),
        Parameter::new("C Ratio", 0.5),
        Parameter::new("C Atk", 0.5),
        Parameter::new("C Rls", 0.5),
        Parameter::new("Thresld", 0.0),
        Parameter::new("G Ratio", 0.5),
        Parameter::new("G Sust", 0.5),
        Parameter::new("G Rls", 0.5),
    ],
);
