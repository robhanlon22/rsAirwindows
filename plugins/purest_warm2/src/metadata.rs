use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PurestWarm2",
    &[
        Parameter::percent("Positive Mix", 0.0),
        Parameter::percent("Negative Mix", 0.0),
    ],
);
