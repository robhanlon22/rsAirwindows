use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Highpass2",
    "rshpat",
    &[
        Parameter::new("Hipass", 0.0),
        Parameter::new("Ls/Tite", 0.5).linear(-1.0, 1.0),
        Parameter::new("Poles", 0.25).linear(0.0, 4.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
