use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ToTape5",
    "rstott",
    &[
        Parameter::new("Louder", 0.25),
        Parameter::new("Softer", 0.0),
        Parameter::new("Fatter", 0.0),
        Parameter::new("Flutter", 0.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
