use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Mackity",
    "rsmkty",
    &[
        Parameter::new("In Trim", 0.1),
        Parameter::new("Out Pad", 1.0),
    ],
);
