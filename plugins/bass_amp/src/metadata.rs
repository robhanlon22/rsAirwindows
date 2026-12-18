use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BassAmp",
    &[
        Parameter::percent("High", 0.75),
        Parameter::percent("Dry", 0.0),
        Parameter::percent("Dub", 0.75),
        Parameter::percent("Sub", 0.0),
    ],
);
