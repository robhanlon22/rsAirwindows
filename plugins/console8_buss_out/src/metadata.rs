use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Console8BussOut", "rsc8bo", &[Parameter::new("Fader", 0.5)]).with_latency(1);
