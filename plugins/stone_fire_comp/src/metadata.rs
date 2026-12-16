use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "StoneFireComp",
    "rsstfc",
    &[
        Parameter::new("Fire Th", 1.0),
        Parameter::new("Attack", 0.5),
        Parameter::new("Release", 0.5),
        Parameter::new("Fire", 0.5),
        Parameter::new("StoneTh", 1.0),
        Parameter::new("Attack", 0.5),
        Parameter::new("Release", 0.5),
        Parameter::new("Stone", 0.5),
        Parameter::new("Range", 0.5),
        Parameter::new("Ratio", 1.0),
    ],
);
