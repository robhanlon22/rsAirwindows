use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SoftGate",
    "rslisg",
    &[
        Parameter::new("Thresh", 0.5),
        Parameter::new("Darken", 0.5),
        Parameter::new("Silence", 0.0),
    ],
);
