use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Infinity",
    &[
        Parameter::percent("Filter", 1.0),
        Parameter::percent("Damping", 0.0),
        Parameter::percent("Size", 0.5),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
