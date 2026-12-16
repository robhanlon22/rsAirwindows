use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("LRConvolve2", "rslrcw", &[Parameter::new("Soar", 0.0)]);
