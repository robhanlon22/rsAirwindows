use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SubTight",
    "rssbtg",
    &[Parameter::new("Trim", 0.3), Parameter::new("Steep", 0.5)],
);
