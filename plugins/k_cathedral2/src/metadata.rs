use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("kCathedral2", &[Parameter::percent("Wetness", 1.0)]);
