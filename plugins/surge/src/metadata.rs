use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Surge",
    &[
        Parameter::percent("Surge", 0.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
