use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "StarChild",
    &[
        Parameter::percent("Sustain", 1.0),
        Parameter::percent("Grain", 0.7),
        Parameter::percent("Dry/Wet", 0.2),
    ],
);
