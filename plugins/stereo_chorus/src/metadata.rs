use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "StereoChorus",
    &[
        Parameter::percent("Speed", 0.0),
        Parameter::percent("Depth", 0.0),
    ],
);
