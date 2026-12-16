use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PowerSag",
    "rspsag",
    &[Parameter::new("Depth", 0.0), Parameter::new("Speed", 0.3)],
);
