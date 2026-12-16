use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "AngleEQ",
    "rsange",
    &[
        Parameter::new("High", 0.5),
        Parameter::new("Mid", 0.4),
        Parameter::new("Low", 0.5),
        Parameter::new("HiFreq", 0.8),
        Parameter::new("MHiFreq", 0.8),
        Parameter::new("MLoFreq", 0.2),
        Parameter::new("LoFreq", 0.2),
        Parameter::new("Inv/Wet", 1.0),
    ],
);
