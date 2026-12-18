use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Doublelay",
    &[
        Parameter::new("Detune", 0.2).linear(-1.0, 1.0),
        Parameter::new("Left Delay", 0.1).unit("s"),
        Parameter::new("Right Delay", 0.2).unit("s"),
        Parameter::percent("Feedback", 0.0),
        Parameter::percent("Dry/Wet", 0.6),
    ],
);
