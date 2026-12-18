use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("ConsoleLABuss", &[Parameter::percent("Master", 1.0)]);
