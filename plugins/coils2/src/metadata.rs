use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Coils2",
    "rscoim",
    &[
        Parameter::new("Saturate", 0.0),
        Parameter::new("Cheapness", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
