use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "uLawEncode",
    &[
        Parameter::percent("Gain", 1.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
