use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("FastDistance", &[Parameter::percent("Distance", 0.0)]);
