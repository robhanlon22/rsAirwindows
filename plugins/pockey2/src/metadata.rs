use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Pockey2",
    "rspocl",
    &[
        Parameter::new("DeFreq", 0.0),
        Parameter::new("DeRez", 0.66).linear(4.0, 16.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
