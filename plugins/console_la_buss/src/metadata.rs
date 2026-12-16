use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("ConsoleLABuss", "rsclab", &[Parameter::new("Master", 1.0)]);
