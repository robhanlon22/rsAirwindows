use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SweetWide",
    "rsswid",
    &[Parameter::new("Soar", 0.0), Parameter::new("Un/Wide", 0.5)],
);
