use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Stonefire",
    "rsstfr",
    &[
        Parameter::new("Air", 0.5),
        Parameter::new("Fire", 0.5),
        Parameter::new("Stone", 0.5),
        Parameter::new("Range", 0.5),
    ],
);
