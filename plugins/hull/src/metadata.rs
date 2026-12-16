use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Hull",
    "rshull",
    &[
        Parameter::new("Freq", 0.0),
        Parameter::new("Bright", 0.5).linear(-1.0, 1.0),
    ],
);
