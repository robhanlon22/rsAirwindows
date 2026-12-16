use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("PurestDrive", "rspurd", &[Parameter::new("Drive", 0.0)]);
