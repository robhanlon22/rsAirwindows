use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ZOutputStage",
    &[
        Parameter::new("Input", 0.1).gain_db(10_000.0, 4.0),
        Parameter::new("Output", 1.0).decibels(),
    ],
);
