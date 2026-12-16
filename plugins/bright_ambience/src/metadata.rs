use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BrightAmbience",
    "rsbrab",
    &[
        Parameter::new("Dry/Wet", 0.0),
        Parameter::new("Sustain", 0.0),
        Parameter::new("Decay", 0.0),
    ],
);
