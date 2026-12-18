use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PurestSaturation",
    &[
        Parameter::new("Input", 0.1).gain_db(10.0, 1.0),
        Parameter::new("Output", 1.0).decibels(),
    ],
);
