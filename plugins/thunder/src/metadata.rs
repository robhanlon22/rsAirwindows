use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Thunder",
    &[
        Parameter::percent("Thunder", 0.0),
        Parameter::new("Output Trim", 1.0).decibels(),
    ],
);
