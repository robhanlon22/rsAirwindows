use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Podcast",
    &[
        Parameter::percent("Boost", 0.5),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
