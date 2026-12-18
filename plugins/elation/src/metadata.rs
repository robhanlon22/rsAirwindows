use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Elation",
    &[
        Parameter::percent("Dry/Wet", 1.0),
        Parameter::new("Personality", 0.3333333).linear(0.0, 3.0),
        Parameter::new("Drive", 0.3333333).linear(0.0, 3.0),
        Parameter::new("Output", 1.0).decibels(),
    ],
);
