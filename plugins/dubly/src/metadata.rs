use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Dubly",
    "rsdbly",
    &[Parameter::new("Dubly", 0.5), Parameter::new("Dry/Wet", 1.0)],
);
