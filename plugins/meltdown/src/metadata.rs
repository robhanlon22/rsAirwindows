use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Meltdown", "rsmtdn", &[Parameter::new("Dry/Wet", 0.0)]);
