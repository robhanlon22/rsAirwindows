use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "GalacticVibe",
    &[
        Parameter::percent("Drift", 0.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
