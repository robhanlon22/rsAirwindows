use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("EdIsDim", "rseddm", &[Parameter::new("ediS/diM", 0.5)]);
