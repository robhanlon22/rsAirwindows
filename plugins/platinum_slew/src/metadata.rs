use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("PlatinumSlew", &[Parameter::percent("Slew", 0.0)]);
