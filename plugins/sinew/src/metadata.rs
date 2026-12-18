use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Sinew", &[Parameter::percent("Sinew", 0.5)]);
