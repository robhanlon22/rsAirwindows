use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DeHiss",
    &[
        Parameter::percent("Threshold", 0.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
