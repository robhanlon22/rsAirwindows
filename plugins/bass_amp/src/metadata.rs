use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BassAmp",
    "rsbasa",
    &[
        Parameter::new("High", 0.75),
        Parameter::new("Dry", 0.0),
        Parameter::new("Dub", 0.75),
        Parameter::new("Sub", 0.0),
    ],
);
