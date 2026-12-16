use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Console7Crunch",
    "rscont",
    &[Parameter::new("Crunch", 0.39)],
);
