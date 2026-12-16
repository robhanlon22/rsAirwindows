use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Console8LiteBuss",
    "rsc8bl",
    &[Parameter::new("Fader", 0.5)],
)
.with_latency(1);
