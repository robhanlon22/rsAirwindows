use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DeRez5",
    &[
        Parameter::percent("Capture Interval", 1.0).short("Interval"),
        Parameter::percent("Trim", 1.0),
        Parameter::percent("Square", 0.0),
        Parameter::percent("Brightness", 1.0),
        Parameter::percent("Bass Cut", 0.0),
        Parameter::new("Output", 1.0).decibels(),
    ],
);
