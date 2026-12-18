use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Discontapeity", &[Parameter::percent("Tape Drive", 0.0)]);
