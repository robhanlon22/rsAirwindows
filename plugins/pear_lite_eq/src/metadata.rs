use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PearLiteEQ",
    "rspeap",
    &[
        Parameter::new("High", 0.5),
        Parameter::new("HMid", 0.5),
        Parameter::new("LMid", 0.5),
        Parameter::new("Bass", 0.5),
    ],
);
