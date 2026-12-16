use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Console8ChannelOut",
    "rsc8co",
    &[Parameter::new("Fader", 0.5)],
);
