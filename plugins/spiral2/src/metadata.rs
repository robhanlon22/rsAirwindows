use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Spiral2",
    "rsspis",
    &[
        Parameter::new("Input", 0.5),
        Parameter::new("Highpass", 0.0),
        Parameter::new("Presence", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
