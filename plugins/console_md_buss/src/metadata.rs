use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("ConsoleMDBuss", &[Parameter::percent("Master", 1.0)]);
