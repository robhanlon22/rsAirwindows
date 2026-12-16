use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DeNoise",
    "rsdnoi",
    &[
        Parameter::new("High", 0.0),
        Parameter::new("HMid", 0.0),
        Parameter::new("Mid", 0.0),
        Parameter::new("LMid", 0.0),
        Parameter::new("Bass", 0.0),
        Parameter::new("Sub", 0.0),
        Parameter::new("Speed", 0.25),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
