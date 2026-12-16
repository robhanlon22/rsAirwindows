use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Silken",
    "rsslkn",
    &[
        Parameter::new("Silken", 0.0),
        Parameter::new("Freq", 0.5),
        Parameter::new("Window", 0.5),
    ],
);
