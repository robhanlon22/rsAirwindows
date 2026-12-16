use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Swell",
    "rsswel",
    &[
        Parameter::new("Thresh", 0.9),
        Parameter::new("Swell", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
