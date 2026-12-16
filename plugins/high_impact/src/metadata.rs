use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "HighImpact",
    "rshimp",
    &[
        Parameter::new("Impact", 0.0),
        Parameter::new("Output Level", 0.0),
        Parameter::new("Dry/Wet", 0.0),
    ],
);
