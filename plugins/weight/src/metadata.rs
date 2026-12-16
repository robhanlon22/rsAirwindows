use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Weight",
    "rswght",
    &[
        Parameter::new("Freq", 0.5).linear(20.0, 120.0).unit("Hz"),
        Parameter::new("Weight", 0.0),
    ],
);
