use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "FromTape",
    "rsfrts",
    &[
        Parameter::new("Louder", 0.5).linear(0.0, 2.0),
        Parameter::new("Softer", 0.5),
        Parameter::new("Weight", 0.5),
        Parameter::new("Output", 0.5).linear(0.0, 2.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
