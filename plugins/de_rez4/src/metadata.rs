use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DeRez4",
    &[
        Parameter::percent("Capture Rate", 0.618),
        Parameter::percent("Brightness", 0.618),
        Parameter::percent("Bass Cut", 0.382),
        Parameter::new("Output", 1.0).decibels(),
    ],
);
