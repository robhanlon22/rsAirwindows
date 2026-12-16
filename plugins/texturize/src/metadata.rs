use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Texturize",
    "rstext",
    &[
        Parameter::new("Bright", 0.5),
        Parameter::new("Punchy", 0.5),
        Parameter::new("Dry/Wet", 0.5),
    ],
);
