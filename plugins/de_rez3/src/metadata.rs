use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DeRez3",
    "rsdrzz",
    &[
        Parameter::new("Rate", 1.0),
        Parameter::new("Rez", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
