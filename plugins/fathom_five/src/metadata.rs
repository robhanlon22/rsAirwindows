use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "FathomFive",
    "rsfatm",
    &[
        Parameter::new("Root Note", 1.0),
        Parameter::new("SubOctave", 0.0),
        Parameter::new("Frequency", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
