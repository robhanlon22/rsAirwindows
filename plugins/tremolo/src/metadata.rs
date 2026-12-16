use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Tremolo",
    "rstrem",
    &[Parameter::new("Speed", 0.5), Parameter::new("Depth", 1.0)],
);
