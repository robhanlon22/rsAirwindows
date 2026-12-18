use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Slew3", &[Parameter::percent("Clamping", 0.0)]);
