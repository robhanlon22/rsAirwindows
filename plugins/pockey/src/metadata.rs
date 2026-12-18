use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Pockey",
    &[
        Parameter::percent("Rate Reduction", 0.0),
        Parameter::percent("Resolution", 0.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
