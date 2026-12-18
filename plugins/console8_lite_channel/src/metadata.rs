use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Console8LiteChannel", &[Parameter::percent("Fader", 0.5)]);
