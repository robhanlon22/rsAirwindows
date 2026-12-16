use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PDChannel",
    "rspdch",
    &[Parameter::new("Gain", 1.0), Parameter::new("Drive", 1.0)],
);
