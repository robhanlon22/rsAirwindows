//! YNotHighpass · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::filters::{Highpass, y::Filter};
use airwindows_dsp::{Descriptor, Parameter};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Filter<Highpass, false>, _>(
    "YNotHighpass",
    "rsyhiq",
    &[
        Parameter::new("Gain", 0.1),
        Parameter::new("Freq", 0.5),
        Parameter::new("Reson8", 0.1),
        Parameter::new("ResEdge", 0.1),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
