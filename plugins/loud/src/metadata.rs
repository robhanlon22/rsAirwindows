use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Loud",
    "rsloud",
    &[
        Parameter::new("Boost", 0.0),
        Parameter::new("Output Level", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
