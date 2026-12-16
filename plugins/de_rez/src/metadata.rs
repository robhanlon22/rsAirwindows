use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DeRez",
    "rsderz",
    &[Parameter::new("Rate", 1.0), Parameter::new("Rez", 1.0)],
);
