use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Inflamer",
    "rsinfl",
    &[
        Parameter::new("Drive", 0.5),
        Parameter::new("Curve", 0.5),
        Parameter::new("Effect", 1.0),
    ],
);
