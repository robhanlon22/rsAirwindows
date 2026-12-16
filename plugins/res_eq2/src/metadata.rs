use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ResEQ2",
    "rsresp",
    &[Parameter::new("MSweep", 0.5), Parameter::new("MBoost", 0.0)],
);
