use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Air3",
    &[
        Parameter::percent("Air", 0.5),
        Parameter::percent("Ground", 0.5),
    ],
);
