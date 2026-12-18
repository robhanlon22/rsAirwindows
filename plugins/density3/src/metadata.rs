use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Density3",
    &[
        Parameter::new("Density", 0.0).linear(-1.0, 4.0),
        Parameter::percent("Highpass", 0.0),
        Parameter::new("Output", 1.0).decibels(),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
