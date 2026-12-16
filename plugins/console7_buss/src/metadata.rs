use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Console7Buss", "rsconr", &[Parameter::new("Master", 1.0)]);
