use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SmoothEQ3",
    &[
        Parameter::percent("High", 0.5),
        Parameter::percent("Mid", 0.5),
        Parameter::percent("Bass", 0.5),
    ],
);
