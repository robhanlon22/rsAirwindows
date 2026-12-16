use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Noise",
    "rsnois",
    &[
        Parameter::new("HighCut", 0.5),
        Parameter::new("LowCut", 0.5),
        Parameter::new("LShape", 0.5),
        Parameter::new("Decay", 1.0),
        Parameter::new("Distnc", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
