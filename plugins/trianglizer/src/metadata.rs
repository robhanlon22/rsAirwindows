use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Trianglizer",
    "rstria",
    &[
        Parameter::new("Tri/Fat", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
