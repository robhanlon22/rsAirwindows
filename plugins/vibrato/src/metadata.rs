use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Vibrato",
    &[
        Parameter::percent("Speed", 0.3),
        Parameter::percent("Depth", 0.0),
        Parameter::percent("FM Speed", 0.4),
        Parameter::percent("FM Depth", 0.0),
        Parameter::new("Invert/Dry/Wet", 1.0).bipolar_percent(),
    ],
);
