use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "CrunchyGrooveWear",
    "rscgrv",
    &[Parameter::new("Freq", 0.064), Parameter::new("Apply", 1.0)],
);
