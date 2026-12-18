use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Hermepass",
    &[
        Parameter::percent("Cutoff", 0.5),
        Parameter::percent("Slope", 0.5),
    ],
);
