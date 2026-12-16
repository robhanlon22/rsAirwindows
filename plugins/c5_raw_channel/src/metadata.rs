use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("C5RawChannel", "rsconn", &[Parameter::new("Center", 0.0)]);
