use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Chamber",
    "rscham",
    &[
        Parameter::new("Bigness", 0.35),
        Parameter::new("Longness", 0.35),
        Parameter::new("Liteness", 0.35),
        Parameter::new("Darkness", 0.35),
        Parameter::new("Wetness", 0.35),
    ],
);
