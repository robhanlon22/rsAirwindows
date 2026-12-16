use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Logical4",
    "rslogv",
    &[
        Parameter::new("Threshold", 0.5)
            .linear(-20.0, 20.0)
            .unit("dB"),
        Parameter::new("Ratio", 0.2)
            .curve(|x| x * x * 15.0 + 1.0)
            .unit("/1"),
        Parameter::new("Speed", 0.192_020_21)
            .curve(|x| x * x * 99.0 + 1.0)
            .unit("ms"),
        Parameter::new("MakeupGn", 0.5)
            .linear(-20.0, 20.0)
            .unit("dB"),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
