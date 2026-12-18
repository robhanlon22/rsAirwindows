use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Console4Buss", &[Parameter::new("Trim", 1.0).decibels()]);
