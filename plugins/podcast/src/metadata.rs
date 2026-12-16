use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Podcast",
    "rspodc",
    &[Parameter::new("Boost", 0.5), Parameter::new("Dry/Wet", 1.0)],
);
