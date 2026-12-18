use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Fracture2",
    &[
        Parameter::percent("Drive", 0.1),
        Parameter::new("Fracture", 0.0).curve(|x| (x * 8.0).trunc()),
        Parameter::percent("Threshold", 0.5),
        Parameter::new("Output", 1.0).decibels(),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
