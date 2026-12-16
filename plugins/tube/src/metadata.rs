use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Tube", "rstube", &[Parameter::new("TUBE", 0.0)]);
