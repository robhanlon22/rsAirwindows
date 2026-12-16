use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "TremoSquare",
    "rstrsq",
    &[Parameter::new("Freq", 0.5), Parameter::new("Dry/Wet", 1.0)],
);
