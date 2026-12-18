use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "StereoEnsemble",
    &[
        Parameter::percent("Depth", 0.5),
        Parameter::percent("Effect Level", 1.0),
    ],
);
