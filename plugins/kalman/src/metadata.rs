use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Kalman",
    "rsklmn",
    &[
        Parameter::new("Kalman", 0.5),
        Parameter::new("Inv/Wet", 1.0),
    ],
);
