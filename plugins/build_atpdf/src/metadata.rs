use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BuildATPDF",
    &[
        Parameter::new("Tap 1", 0.5).linear(-1.0, 1.0),
        Parameter::new("Tap 2", 0.5).linear(-1.0, 1.0),
        Parameter::new("Tap 3", 0.5).linear(-1.0, 1.0),
        Parameter::new("Tap 4", 0.5).linear(-1.0, 1.0),
        Parameter::new("Tap 5", 0.5).linear(-1.0, 1.0),
        Parameter::new("Tap 6", 0.5).linear(-1.0, 1.0),
        Parameter::new("Tap 7", 0.5).linear(-1.0, 1.0),
        Parameter::new("Tap 8", 0.5).linear(-1.0, 1.0),
        Parameter::new("Tap 9", 0.5).linear(-1.0, 1.0),
        Parameter::new("Tap 10", 0.5).linear(-1.0, 1.0),
    ],
);
