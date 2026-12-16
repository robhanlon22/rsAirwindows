use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ChromeOxide",
    "rscroy",
    &[Parameter::new("Intense", 0.5), Parameter::new("Bias", 0.5)],
);
