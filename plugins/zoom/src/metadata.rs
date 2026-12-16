use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Zoom", "rszoom", &[Parameter::new("Zoom", 0.5)]);
