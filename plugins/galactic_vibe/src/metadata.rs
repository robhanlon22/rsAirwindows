use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "GalacticVibe",
    "rsglvb",
    &[Parameter::new("Drift", 0.0), Parameter::new("Dry/Wet", 1.0)],
);
