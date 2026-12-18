use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Console7Cascade", &[Parameter::percent("Cascade", 0.39)]);
