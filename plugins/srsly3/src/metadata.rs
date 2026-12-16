use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Srsly3",
    "rssrsn",
    &[
        Parameter::new("Center", 0.5),
        Parameter::new("Space", 0.5),
        Parameter::new("Level", 1.0),
        Parameter::new("Q", 0.5),
        Parameter::new("Nonlin", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
