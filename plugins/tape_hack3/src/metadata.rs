use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "TapeHack3",
    "rstha3",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Output", 1.0),
        Parameter::new("Smooth", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
