use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "kCyberCity",
    &[
        Parameter::percent("Feedback", 0.5),
        Parameter::percent("Position", 1.0),
        Parameter::percent("Dry/Wet", 0.5),
    ],
);
