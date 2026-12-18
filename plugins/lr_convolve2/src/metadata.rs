use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("LRConvolve2", &[Parameter::percent("Soar", 0.0)]);
