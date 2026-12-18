use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Tremolo",
    &[
        Parameter::percent("Speed", 0.5),
        Parameter::percent("Depth", 1.0),
    ],
);
