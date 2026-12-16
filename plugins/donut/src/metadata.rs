use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Donut",
    "rsdonu",
    &[
        Parameter::new("Attack", 0.5),
        Parameter::new("Release", 0.5),
        Parameter::new("BaseFrq", 1.0),
        Parameter::new("MoveFrq", 0.5),
        Parameter::new("BaseRes", 0.0),
        Parameter::new("MoveRes", 0.5),
        Parameter::new("Output", 1.0),
    ],
);
