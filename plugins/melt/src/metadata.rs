use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Melt",
    &[
        Parameter::percent("Depth", 0.25),
        Parameter::percent("Range", 0.75),
        Parameter::percent("Output", 1.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
