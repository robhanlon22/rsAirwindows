use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DeEss",
    "rsdess",
    &[
        Parameter::new("Intense", 0.0),
        Parameter::new("Max DS", 0.5).curve(|x| (x - 1.0) * 48.0),
        Parameter::new("Freq", 0.5),
    ],
);
