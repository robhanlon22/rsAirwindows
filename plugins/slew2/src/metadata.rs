use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Slew2", "rsslw2", &[Parameter::new("Clamping", 0.0)]);
