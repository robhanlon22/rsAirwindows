use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Pear2",
    "rspeas",
    &[
        Parameter::new("Freq", 1.0),
        Parameter::new("NonLin", 0.5),
        Parameter::new("Poles", 0.5),
        Parameter::new("Inv/Wet", 1.0),
    ],
);
