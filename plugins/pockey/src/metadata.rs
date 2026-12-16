use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Pockey",
    "rspock",
    &[
        Parameter::new("DeFreq", 0.0),
        Parameter::new("DeRez", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
