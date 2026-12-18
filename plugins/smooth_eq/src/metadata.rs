use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SmoothEQ",
    &[
        Parameter::percent("High", 0.5),
        Parameter::percent("Mid", 0.5),
        Parameter::percent("Low", 0.5),
        Parameter::percent("High Crossover", 0.6),
        Parameter::percent("Low Crossover", 0.4),
    ],
);
