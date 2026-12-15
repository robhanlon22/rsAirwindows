//! StarChild2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Parameter, grain::Reflections};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Reflections<true>, _>(
    "StarChild2",
    "rsstas",
    &[
        Parameter::new("Sustain", 1.0),
        Parameter::new("Grain", 0.7),
        Parameter::new("Dry/Wet", 0.2),
    ],
);
