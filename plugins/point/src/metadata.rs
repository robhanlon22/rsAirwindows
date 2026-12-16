use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Point",
    "rspoit",
    &[
        Parameter::new("Input Trim", 0.5)
            .linear(-12.0, 12.0)
            .unit("dB"),
        Parameter::new("Point", 0.5).linear(-1.0, 1.0),
        Parameter::new("Reaction Speed", 0.5),
    ],
);
