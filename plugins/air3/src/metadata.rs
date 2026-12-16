use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Air3",
    "rsaiyt",
    &[Parameter::new("Air", 0.5), Parameter::new("Gnd", 0.5)],
);
