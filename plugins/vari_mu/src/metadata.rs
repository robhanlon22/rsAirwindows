use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "VariMu",
    &[
        Parameter::percent("Intensity", 0.0),
        Parameter::percent("Speed", 0.5),
        Parameter::percent("Output", 1.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
