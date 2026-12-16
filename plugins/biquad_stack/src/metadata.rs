use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BiquadStack",
    "rsbiqk",
    &[
        Parameter::new("Freq", 0.5),
        Parameter::new("Level", 0.5),
        Parameter::new("Reso", 0.5),
    ],
);
