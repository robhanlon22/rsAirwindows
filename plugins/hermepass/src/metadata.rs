use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Hermepass",
    "rsherm",
    &[Parameter::new("Cutoff", 0.5), Parameter::new("Slope", 0.5)],
);
