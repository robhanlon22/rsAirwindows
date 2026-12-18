use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ClearCoat",
    &[
        Parameter::new("Pattern", 0.5).menu(airwindows_dsp::reverb::four::PATTERNS),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
