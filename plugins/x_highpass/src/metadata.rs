use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "XHighpass",
    "rsxhip",
    &[
        Parameter::new("Gain", 0.5),
        Parameter::new("Freq", 1.0),
        Parameter::new("Nuke", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
