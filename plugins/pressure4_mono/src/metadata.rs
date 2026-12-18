use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::mono(
    "Pressure4Mono",
    &[
        Parameter::percent("Pressure", 0.0),
        Parameter::percent("Speed", 0.2),
        Parameter::new("Gain Curve", 1.0).linear(-1.0, 1.0),
        Parameter::new("Output Gain", 1.0).decibels(),
    ],
);
