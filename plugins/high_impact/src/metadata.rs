use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "HighImpact",
    &[
        Parameter::percent("Impact", 0.0),
        Parameter::new("Output Level", 0.0).decibels(),
        Parameter::percent("Dry/Wet", 0.0),
    ],
);
