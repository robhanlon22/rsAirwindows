use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Sweeten", &[Parameter::percent("Sweeten", 0.0)]);
