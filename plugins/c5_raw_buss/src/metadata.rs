use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("C5RawBuss", "rsconm", &[Parameter::new("Center", 0.0)]);
