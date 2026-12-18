use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Dynamics2",
    &[
        Parameter::percent("Threshold", 1.0),
        Parameter::percent("Attack", 0.5),
        Parameter::percent("Release", 0.5),
        Parameter::percent("Gate", 0.0),
    ],
);
