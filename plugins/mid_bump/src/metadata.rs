use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "MidBump",
    "rsmidb",
    &[
        Parameter::new("High", 0.0),
        Parameter::new("HighF", 0.5),
        Parameter::new("HighQ", 0.5),
        Parameter::new("Mid", 0.0),
        Parameter::new("MidF", 0.5),
        Parameter::new("MidQ", 0.5),
        Parameter::new("Low", 0.0),
        Parameter::new("LowF", 0.5),
        Parameter::new("LowQ", 0.5),
    ],
);
