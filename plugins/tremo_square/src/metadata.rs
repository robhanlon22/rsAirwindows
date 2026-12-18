use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "TremoSquare",
    &[
        Parameter::percent("Frequency", 0.5),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
