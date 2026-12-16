use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "kChamberAR",
    "rskcha",
    &[
        Parameter::new("Input", 1.0),
        Parameter::new("Delay", 0.5),
        Parameter::new("Regen", 0.0),
        Parameter::new("Low Cut", 0.0),
        Parameter::new("Wetness", 0.5),
    ],
);
