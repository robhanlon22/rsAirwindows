use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PurestDualPan",
    &[
        Parameter::percent("Left Volume", 0.5),
        Parameter::new("Left Pan", 0.0).bipolar_percent(),
        Parameter::percent("Right Volume", 0.5),
        Parameter::new("Right Pan", 1.0).bipolar_percent(),
    ],
);
