//! EveryTrim · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Parameter, routing};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<routing::Trim<24>, _>(
    "EveryTrim",
    "rsevtr",
    &[
        Parameter::new("Left", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Right", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Mid", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Side", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Master", 0.5).linear(-12.0, 12.0).unit("dB"),
    ],
);
