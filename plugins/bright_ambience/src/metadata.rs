use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BrightAmbience",
    &[
        Parameter::percent("Dry/Wet", 0.0),
        Parameter::percent("Sustain", 0.0),
        Parameter::percent("Decay", 0.0),
    ],
);
