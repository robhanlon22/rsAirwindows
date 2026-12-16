use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Highpass",
    "rshpas",
    &[
        Parameter::new("Highpass", 0.0),
        Parameter::new("Loose/Tight", 0.5).linear(-1.0, 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
