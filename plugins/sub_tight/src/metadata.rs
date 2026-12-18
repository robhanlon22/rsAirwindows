use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SubTight",
    &[
        Parameter::percent("Trim", 0.3),
        Parameter::percent("Steepness", 0.5),
    ],
);
