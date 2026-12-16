use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Slew3", "rsslex", &[Parameter::new("Clampng", 0.0)]);
