use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Reverb",
    "rsrevb",
    &[Parameter::new("Big", 0.5), Parameter::new("Wet", 0.5)],
);
