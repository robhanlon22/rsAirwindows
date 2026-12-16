use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("FastDistance", "rsfdis", &[Parameter::new("Distnce", 0.0)]);
