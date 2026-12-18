use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Acceleration2",
    &[
        Parameter::percent("Limit", 0.32),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
