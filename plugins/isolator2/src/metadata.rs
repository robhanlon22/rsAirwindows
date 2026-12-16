use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Isolator2",
    "rsisom",
    &[
        Parameter::new("Freq", 1.0),
        Parameter::new("Reso", 0.0),
        Parameter::new("High", 0.0),
        Parameter::new("Low", 1.0),
    ],
);
