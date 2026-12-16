use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("MidSide", "rsmdsd", &[Parameter::new("Mid/Side", 0.5)]);
