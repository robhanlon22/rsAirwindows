use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Shape",
    &[
        Parameter::percent("Shape", 0.5),
        Parameter::percent("Negative/Positive", 0.5).short("Neg/Pos"),
    ],
);
