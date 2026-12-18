use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Pressure6",
    &[
        Parameter::percent("Compression", 0.0),
        Parameter::percent("Ratio", 1.0),
    ],
);
