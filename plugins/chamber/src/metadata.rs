use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Chamber",
    &[
        Parameter::percent("Size", 0.35),
        Parameter::percent("Decay", 0.35),
        Parameter::percent("Lightness", 0.35),
        Parameter::percent("Darkness", 0.35),
        Parameter::percent("Wetness", 0.35),
    ],
);
