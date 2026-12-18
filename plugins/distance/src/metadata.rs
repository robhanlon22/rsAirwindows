use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Distance",
    &[
        Parameter::percent("Distance", 0.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
