use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "MackEQ",
    "rsmkeq",
    &[
        Parameter::new("Trim", 0.1),
        Parameter::new("Hi", 0.5),
        Parameter::new("Lo", 0.5),
        Parameter::new("Gain", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
