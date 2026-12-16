use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Console8LiteChannel",
    "rsc8cl",
    &[Parameter::new("Fader", 0.5)],
);
