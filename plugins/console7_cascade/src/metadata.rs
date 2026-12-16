use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Console7Cascade",
    "rscons",
    &[Parameter::new("Cascade", 0.39)],
);
