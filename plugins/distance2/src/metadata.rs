use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Distance2",
    "rsdisu",
    &[
        Parameter::new("Atmosph", 0.85),
        Parameter::new("Darken", 0.618),
        Parameter::new("Dry/Wet", 0.618),
    ],
);
