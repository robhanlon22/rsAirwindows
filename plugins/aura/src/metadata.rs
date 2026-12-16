use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Aura",
    "rsaura",
    &[
        Parameter::new("Voicing", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
