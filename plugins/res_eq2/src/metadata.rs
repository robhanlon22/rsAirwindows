use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ResEQ2",
    &[
        Parameter::percent("Mid Sweep", 0.5),
        Parameter::percent("Mid Boost", 0.0),
    ],
);
