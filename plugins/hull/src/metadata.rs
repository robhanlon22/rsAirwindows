use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Hull",
    &[
        Parameter::percent("Frequency", 0.0),
        Parameter::new("Brightness", 0.5).linear(-1.0, 1.0),
    ],
);
