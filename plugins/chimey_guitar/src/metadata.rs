use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ChimeyGuitar",
    "rscgtr",
    &[
        Parameter::new("Compres", 0.5),
        Parameter::new("Presnce", 0.8),
        Parameter::new("High", 0.7),
        Parameter::new("Mid", 0.5),
        Parameter::new("Low", 0.7),
        Parameter::new("Sub", 0.4),
        Parameter::new("HSpeakr", 0.8),
        Parameter::new("LSpeakr", 0.4),
        Parameter::new("Speed", 0.3),
        Parameter::new("Output", 1.0),
    ],
);
