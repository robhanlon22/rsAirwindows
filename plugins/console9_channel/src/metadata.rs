use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Console9Channel",
    "rscn9c",
    &[Parameter::new("Pan", 0.5), Parameter::new("Fader", 0.5)],
);
