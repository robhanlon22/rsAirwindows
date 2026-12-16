use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Shape",
    "rsshap",
    &[Parameter::new("Shape", 0.5), Parameter::new("Neg/Pos", 0.5)],
);
