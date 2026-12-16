use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Console4Buss", "rsconi", &[Parameter::new("Trim", 1.0)]);
