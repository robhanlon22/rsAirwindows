use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("PlatinumSlew", "rsplsl", &[Parameter::new("Slew", 0.0)]);
