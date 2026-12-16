use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Galactic3",
    "rsgalc",
    &[
        Parameter::new("Replace", 0.5),
        Parameter::new("Brightns", 0.5),
        Parameter::new("Detune", 0.5),
        Parameter::new("Derez", 1.0),
        Parameter::new("Bigness", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
