use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Apicolypse",
    &[
        Parameter::percent("Hardness", 0.7),
        Parameter::new("Personality", 0.3333333).linear(0.0, 3.0),
        Parameter::new("Drive", 0.3333333).linear(0.0, 3.0),
        Parameter::new("Output", 1.0).decibels(),
    ],
);
