use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Slew", &[Parameter::percent("Clamping", 0.0)]);
