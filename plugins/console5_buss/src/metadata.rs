use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Console5Buss", "rsconk", &[Parameter::new("Input", 1.0)]);
