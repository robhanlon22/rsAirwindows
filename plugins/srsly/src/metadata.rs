use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Srsly",
    "rssrsl",
    &[
        Parameter::new("Center", 0.0),
        Parameter::new("Space", 0.0),
        Parameter::new("Level", 1.0),
        Parameter::new("Q", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
