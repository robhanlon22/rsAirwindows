use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("SideDull", "rssidd", &[Parameter::new("Cutoff", 0.0)]);
