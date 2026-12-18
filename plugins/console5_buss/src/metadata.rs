use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Console5Buss", &[Parameter::new("Input", 1.0).decibels()]);
