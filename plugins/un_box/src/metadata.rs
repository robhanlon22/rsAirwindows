use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "UnBox",
    &[
        Parameter::new("Input", 0.5).gain_db(2.0, 1.0),
        Parameter::percent("Amount", 0.0),
        Parameter::new("Output", 0.5).gain_db(2.0, 1.0),
    ],
);
