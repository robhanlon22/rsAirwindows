use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::mono(
    "SoftGateMono",
    "rslisf",
    &[
        Parameter::new("Bright Threshold", 0.5),
        Parameter::new("Darken Speed", 0.5),
        Parameter::new("Base Silence", 0.0),
    ],
);
