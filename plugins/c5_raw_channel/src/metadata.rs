use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("C5RawChannel", &[Parameter::percent("Centering", 0.0)]);
