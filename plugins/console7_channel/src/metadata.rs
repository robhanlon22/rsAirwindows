use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Console7Channel",
    "rsconq",
    &[Parameter::new("Fader", 0.772)],
);
