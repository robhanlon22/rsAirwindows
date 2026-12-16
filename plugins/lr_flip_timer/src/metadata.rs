use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "LRFlipTimer",
    "rslrft",
    &[Parameter::new("Minutes", 0.0).linear(1.0, 10.0)],
);
