use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "kPlate240",
    "rskplg",
    &[
        Parameter::new("Input", 1.0),
        Parameter::new("Regen", 0.5),
        Parameter::new("DeRez", 1.0),
        Parameter::new("Predlay", 0.0),
        Parameter::new("Wetness", 0.25),
    ],
);
