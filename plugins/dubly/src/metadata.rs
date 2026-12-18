use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Dubly",
    &[
        Parameter::percent("Emphasis", 0.5),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
