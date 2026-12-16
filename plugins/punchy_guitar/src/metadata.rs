use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PunchyGuitar",
    "rspugt",
    &[
        Parameter::new("Drive", 0.7),
        Parameter::new("Presnce", 0.1),
        Parameter::new("High", 0.8),
        Parameter::new("Mid", 0.6),
        Parameter::new("Low", 0.4),
        Parameter::new("Sub", 0.1),
        Parameter::new("HSpeakr", 0.8),
        Parameter::new("LSpeakr", 0.5),
        Parameter::new("Gate", 0.0),
        Parameter::new("Output", 0.3),
    ],
);
