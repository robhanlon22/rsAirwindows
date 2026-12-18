use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Spiral2",
    &[
        Parameter::new("Input", 0.5).gain_db(4.0, 2.0),
        Parameter::percent("Highpass", 0.0),
        Parameter::percent("Presence", 0.5),
        Parameter::new("Output", 1.0).decibels(),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
