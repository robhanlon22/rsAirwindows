use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Cojones",
    "rsCojo",
    &[
        Parameter::new("Breathy", 0.5).linear(0.0, 2.0),
        Parameter::new("Cojones", 0.5).linear(0.0, 2.0),
        Parameter::new("Body", 0.5).linear(0.0, 2.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
