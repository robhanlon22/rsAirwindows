use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PurestWarm2",
    "rspuwn",
    &[
        Parameter::new("Dry/Pos", 0.0),
        Parameter::new("Dry/Neg", 0.0),
    ],
);
