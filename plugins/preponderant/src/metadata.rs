use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Preponderant",
    "rsprpo",
    &[
        Parameter::new("Narrow", 0.25),
        Parameter::new("Medium", 0.5),
        Parameter::new("Wide", 0.75),
        Parameter::new("Resonan", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
