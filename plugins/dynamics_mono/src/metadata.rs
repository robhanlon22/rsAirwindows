use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::mono(
    "DynamicsMono",
    &[
        Parameter::percent("Compression", 0.0),
        Parameter::percent("Speed", 0.5),
        Parameter::percent("Gate", 0.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
