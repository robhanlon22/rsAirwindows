use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SmoothEQ3",
    "rssme3",
    &[
        Parameter::new("High", 0.5),
        Parameter::new("Mid", 0.5),
        Parameter::new("Bass", 0.5),
    ],
);
