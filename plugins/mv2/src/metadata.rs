use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "MV2",
    &[
        Parameter::percent("Depth", 0.5),
        Parameter::percent("Brightness", 0.5),
        Parameter::percent("Feedback", 0.5),
        Parameter::new("Output", 1.0).decibels(),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
