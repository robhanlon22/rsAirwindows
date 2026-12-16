use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "HardVacuum",
    "rshrdv",
    &[
        Parameter::new("Drive", 0.0).linear(0.0, 2.0),
        Parameter::new("Warmth", 0.0),
        Parameter::new("Aura", 0.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
