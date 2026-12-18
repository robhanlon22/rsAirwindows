use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Srsly3",
    &[
        Parameter::percent("Center", 0.5),
        Parameter::percent("Space", 0.5),
        Parameter::percent("Level", 1.0),
        Parameter::percent("Q", 0.5),
        Parameter::percent("Nonlinearity", 0.5),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
