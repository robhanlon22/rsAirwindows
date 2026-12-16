use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("PurestWarm3", "rspuwo", &[Parameter::new("Asym", 0.5)]);
