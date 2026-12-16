use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("FastDistance2", "rsfds2", &[Parameter::new("Distnce", 0.0)]);
