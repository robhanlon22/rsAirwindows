use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Console7Crunch", &[Parameter::percent("Crunch", 0.39)]);
