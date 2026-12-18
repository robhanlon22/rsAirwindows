use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Console7Buss", &[Parameter::percent("Master", 1.0)]);
