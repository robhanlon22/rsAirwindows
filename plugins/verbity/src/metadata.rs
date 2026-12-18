use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Verbity",
    &[
        Parameter::percent("Size", 0.25),
        Parameter::percent("Decay", 0.0),
        Parameter::percent("Darkness", 0.25),
        Parameter::percent("Wetness", 0.25),
    ],
);
