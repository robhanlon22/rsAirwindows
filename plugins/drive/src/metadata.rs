use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Drive",
    &[
        Parameter::percent("Drive", 0.0),
        Parameter::percent("Highpass", 0.0),
        Parameter::new("Output Level", 1.0).decibels(),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
