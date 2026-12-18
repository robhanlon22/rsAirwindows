use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("MidSide", &[Parameter::percent("Mid/Side", 0.5)]);
