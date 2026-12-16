use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::mono(
    "Console9ChannelMono",
    "rscn9m",
    &[Parameter::new("Fader", 0.5)],
);
