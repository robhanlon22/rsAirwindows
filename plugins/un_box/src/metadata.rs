use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "UnBox",
    "rsunbx",
    &[
        Parameter::new("Input", 0.5).linear(0.0, 2.0),
        Parameter::new("UnBox", 0.0),
        Parameter::new("Output", 0.5).linear(0.0, 2.0),
    ],
);
