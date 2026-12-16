use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Console0Buss",
    "rscn0b",
    &[Parameter::new("Vol", 0.5), Parameter::new("Pan", 0.5)],
);
