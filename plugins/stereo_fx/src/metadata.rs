use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "StereoFX",
    &[
        Parameter::percent("Width", 0.0),
        Parameter::percent("Mono Bass", 0.0),
        Parameter::percent("Center Squish", 0.0),
    ],
);
