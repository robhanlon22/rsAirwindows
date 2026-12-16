use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BezEQ",
    "rsbzeq",
    &[
        Parameter::new("Treble", 0.5),
        Parameter::new("x", 0.618),
        Parameter::new("Mid", 0.5),
        Parameter::new("x", 0.382),
        Parameter::new("Bass", 0.5),
    ],
);
