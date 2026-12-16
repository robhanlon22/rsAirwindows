use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "LRConvolve3",
    "rslrcx",
    &[
        Parameter::new("Smooth", 0.0),
        Parameter::new("Channel", 0.0),
    ],
);
