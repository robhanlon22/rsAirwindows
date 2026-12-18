use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("TapeBias", &[Parameter::percent("Bias", 0.5)]);
