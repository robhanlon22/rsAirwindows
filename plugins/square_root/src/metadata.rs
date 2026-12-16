use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SquareRoot",
    "rssqrt",
    &[
        Parameter::new("In", 0.5),
        Parameter::new("Soar", 0.0),
        Parameter::new("Out", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
