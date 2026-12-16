use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "NCSeventeen",
    "rsncse",
    &[
        Parameter::new("LOUDER", 0.0).linear(0.0, 24.0).unit("dB"),
        Parameter::new("Output", 1.0),
    ],
);
