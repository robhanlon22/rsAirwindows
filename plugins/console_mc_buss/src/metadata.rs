use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("ConsoleMCBuss", "rscmcb", &[Parameter::new("Master", 1.0)]);
