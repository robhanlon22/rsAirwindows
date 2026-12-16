use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Sweeten", "rsswee", &[Parameter::new("Sweeten", 0.0)]);
