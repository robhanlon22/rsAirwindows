use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PurestSaturation",
    "rspusa",
    &[Parameter::new("Input", 0.1), Parameter::new("Output", 1.0)],
);
