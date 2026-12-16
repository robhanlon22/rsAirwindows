use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Hypersoft",
    "rshpso",
    &[
        Parameter::new("Input", 0.5),
        Parameter::new("Depth", 0.5),
        Parameter::new("Bright", 0.5),
        Parameter::new("Output", 0.5),
    ],
);
