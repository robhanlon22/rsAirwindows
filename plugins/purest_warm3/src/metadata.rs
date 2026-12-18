use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("PurestWarm3", &[Parameter::percent("Asymmetry", 0.5)]);
