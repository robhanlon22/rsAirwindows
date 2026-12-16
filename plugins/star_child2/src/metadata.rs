use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "StarChild2",
    "rsstas",
    &[
        Parameter::new("Sustain", 1.0),
        Parameter::new("Grain", 0.7),
        Parameter::new("Dry/Wet", 0.2),
    ],
);
