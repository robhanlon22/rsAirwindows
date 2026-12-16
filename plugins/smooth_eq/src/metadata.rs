use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SmoothEQ",
    "rssmeq",
    &[
        Parameter::new("High", 0.5),
        Parameter::new("Mid", 0.5),
        Parameter::new("Low", 0.5),
        Parameter::new("XoverH", 0.6),
        Parameter::new("XoverL", 0.4),
    ],
);
