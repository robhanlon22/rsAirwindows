use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("FastDistance2", &[Parameter::percent("Distance", 0.0)]);
