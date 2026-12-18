use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Console8LiteBuss", &[Parameter::percent("Fader", 0.5)]).with_latency(1);
