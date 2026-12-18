use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Hombre",
    &[
        Parameter::percent("Voicing", 0.421),
        Parameter::percent("Intensity", 0.5),
    ],
);
