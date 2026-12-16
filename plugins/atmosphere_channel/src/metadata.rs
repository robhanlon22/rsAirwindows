use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "AtmosphereChannel",
    "rsatch",
    &[Parameter::new("Input", 1.0)],
);
