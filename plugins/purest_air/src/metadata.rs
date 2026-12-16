use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PurestAir",
    "rspair",
    &[
        Parameter::new("Boost", 0.5).linear(-1.0, 1.0),
        Parameter::new("Limit", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
