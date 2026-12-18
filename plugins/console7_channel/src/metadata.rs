use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Console7Channel", &[Parameter::percent("Fader", 0.772)]);
