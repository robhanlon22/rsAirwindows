use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Flutter", "rsflut", &[Parameter::new("Flutter", 0.0)]);
