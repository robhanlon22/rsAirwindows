use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("EdIsDim", &[Parameter::percent("Side/Mid", 0.5)]);
