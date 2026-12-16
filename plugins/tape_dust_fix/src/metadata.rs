use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "TapeDustFix",
    "rstduf",
    &[Parameter::new("Dust", 0.0), Parameter::new("Dry/Wet", 1.0)],
);
