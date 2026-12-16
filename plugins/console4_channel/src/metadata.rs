use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Console4Channel", "rsconh", &[Parameter::new("Trim", 1.0)]);
