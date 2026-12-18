use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SingleEndedTriode",
    &[
        Parameter::percent("Triode", 0.0),
        Parameter::percent("Class AB", 0.0),
        Parameter::percent("Class B", 0.0),
        Parameter::percent("Dry/Wet", 0.0),
    ],
);
