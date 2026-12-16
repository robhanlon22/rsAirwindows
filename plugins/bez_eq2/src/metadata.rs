use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BezEQ2",
    "rsbzer",
    &[
        Parameter::new("Treble", 0.5),
        Parameter::new("x", 0.75),
        Parameter::new("Mid", 0.5),
        Parameter::new("x", 0.25),
        Parameter::new("Bass", 0.5),
    ],
);
