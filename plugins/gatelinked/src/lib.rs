//! Gatelinked · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Parameter, gate::Linked};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Linked, _>(
    "Gatelinked",
    "rsgtll",
    &[
        Parameter::new("Threshold", 0.0),
        Parameter::new("Treble Sustain", 1.0),
        Parameter::new("Bass Sustain", 0.5),
        Parameter::new("Attack Speed", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
