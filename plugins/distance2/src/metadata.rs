use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Distance2",
    &[
        Parameter::percent("Atmosphere", 0.85),
        Parameter::percent("Darken", 0.618),
        Parameter::percent("Dry/Wet", 0.618),
    ],
);
