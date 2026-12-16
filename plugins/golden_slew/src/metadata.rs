use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("GoldenSlew", "rsgdsl", &[Parameter::new("Slew", 0.0)]);
