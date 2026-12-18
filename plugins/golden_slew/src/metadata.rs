use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("GoldenSlew", &[Parameter::percent("Slew", 0.0)]);
