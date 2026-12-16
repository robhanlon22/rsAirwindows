use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Holt",
    "rsholt",
    &[
        Parameter::new("Freq", 1.0),
        Parameter::new("Reso", 0.5),
        Parameter::new("Poles", 1.0).linear(0.0, 4.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
