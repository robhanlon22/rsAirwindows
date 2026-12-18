use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Flutter", &[Parameter::percent("Flutter", 0.0)]);
