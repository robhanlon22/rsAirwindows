use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Cabs2",
    "rscab2",
    &[
        Parameter::new("Lowpass", 1.0),
        Parameter::new("Hipass", 0.0),
    ],
);
