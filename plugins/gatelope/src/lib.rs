//! Gatelope · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Parameter, gate::Gatelope};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Gatelope, _>(
    "Gatelope",
    "rsgtlp",
    &[
        Parameter::new("Thresh", 0.0),
        Parameter::new("TrebSus", 1.0),
        Parameter::new("BassSus", 0.5),
        Parameter::new("AttackS", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
