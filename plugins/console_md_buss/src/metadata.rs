use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("ConsoleMDBuss", "rscmcd", &[Parameter::new("Master", 1.0)]);
