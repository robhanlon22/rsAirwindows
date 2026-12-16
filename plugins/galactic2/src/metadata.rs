use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Galactic2",
    "rsgalb",
    &[
        Parameter::new("Drive", 0.5),
        Parameter::new("Sustain", 0.5),
        Parameter::new("Darken", 0.5),
        Parameter::new("Wetness", 1.0),
    ],
);
