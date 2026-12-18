use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DeBez",
    &[
        Parameter::percent("Capture Rate", 0.5),
        Parameter::percent("Resolution", 0.5),
        Parameter::new("Invert/Dry/Wet", 1.0).bipolar_percent(),
    ],
);
