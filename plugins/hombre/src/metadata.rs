use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Hombre",
    "rshmbr",
    &[
        Parameter::new("Voicing", 0.421),
        Parameter::new("Intensity", 0.5),
    ],
);
