use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Slew", "rsslew", &[Parameter::new("Clamping", 0.0)]);
