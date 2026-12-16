use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BlockParty",
    "rsblok",
    &[Parameter::new("Pound", 0.0), Parameter::new("Dry/Wet", 1.0)],
);
