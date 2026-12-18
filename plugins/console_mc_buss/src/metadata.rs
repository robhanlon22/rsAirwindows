use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("ConsoleMCBuss", &[Parameter::percent("Master", 1.0)]);
