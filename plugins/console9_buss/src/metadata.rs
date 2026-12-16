use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Console9Buss",
    "rscn9b",
    &[Parameter::new("Pan", 0.5), Parameter::new("Fader", 0.5)],
);
