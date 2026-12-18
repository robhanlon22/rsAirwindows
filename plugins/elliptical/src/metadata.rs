use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Elliptical",
    &[
        Parameter::percent("Cutoff", 0.5),
        Parameter::percent("Slope", 0.5),
    ],
);
