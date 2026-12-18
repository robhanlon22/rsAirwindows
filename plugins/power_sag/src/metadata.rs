use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PowerSag",
    &[
        Parameter::percent("Depth", 0.0),
        Parameter::percent("Speed", 0.3),
    ],
);
