use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "MV",
    "rsmvmv",
    &[
        Parameter::new("Depth", 0.5),
        Parameter::new("Bright", 0.5),
        Parameter::new("Regen", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
