use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Floor",
    &[
        Parameter::percent("Floor", 0.0),
        Parameter::percent("Drive", 0.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
