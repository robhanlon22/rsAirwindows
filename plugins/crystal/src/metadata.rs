use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Crystal",
    "rscrys",
    &[
        Parameter::new("Hardnss", 0.7),
        Parameter::new("Personl", 1.0),
        Parameter::new("Drive", 0.333).linear(0.0, 3.0),
        Parameter::new("Output", 1.0),
    ],
);
