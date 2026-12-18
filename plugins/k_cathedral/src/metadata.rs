use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("kCathedral", &[Parameter::percent("Wetness", 1.0)]);
