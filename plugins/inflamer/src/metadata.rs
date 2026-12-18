use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Inflamer",
    &[
        Parameter::percent("Drive", 0.5),
        Parameter::percent("Curve", 0.5),
        Parameter::percent("Effect", 1.0),
    ],
);
