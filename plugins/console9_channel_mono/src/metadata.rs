use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::mono("Console9ChannelMono", &[Parameter::percent("Fader", 0.5)]);
