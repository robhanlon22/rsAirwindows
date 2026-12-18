use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Exciter",
    &[
        Parameter::percent("Frequency", 0.6),
        Parameter::percent("Excite", 0.0),
    ],
);
