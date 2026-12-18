use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "uLawDecode",
    &[
        Parameter::percent("Gain", 1.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
