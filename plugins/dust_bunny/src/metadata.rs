use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("DustBunny", &[Parameter::percent("Dropouts", 0.0)]);
