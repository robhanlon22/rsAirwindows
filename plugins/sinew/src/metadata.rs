use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Sinew", "rssinw", &[Parameter::new("Sinew", 0.5)]);
