use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "HardVacuum",
    &[
        Parameter::new("Drive", 0.0).linear(0.0, 2.0),
        Parameter::percent("Warmth", 0.0),
        Parameter::percent("Aura", 0.0),
        Parameter::new("Output", 1.0).decibels(),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
