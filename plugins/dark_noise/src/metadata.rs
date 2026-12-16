use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DarkNoise",
    "rsdkns",
    &[
        Parameter::new("Freq", 0.5),
        Parameter::new("Dark", 1.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
