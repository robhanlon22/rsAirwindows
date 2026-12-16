use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Lowpass",
    "rslops",
    &[
        Parameter::new("Lowpass", 1.0),
        Parameter::new("Soft/Hard", 0.5).linear(-1.0, 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
