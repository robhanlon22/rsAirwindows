use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("PurestDrive", &[Parameter::percent("Drive", 0.0)]);
