use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "kCosmos",
    "rskcsm",
    &[
        Parameter::new("Regen", 0.5),
        Parameter::new("Derez", 1.0),
        Parameter::new("Filter", 0.5),
        Parameter::new("EarlyRF", 0.5),
        Parameter::new("Predlay", 0.0),
        Parameter::new("Dry/Wet", 0.5),
    ],
);
