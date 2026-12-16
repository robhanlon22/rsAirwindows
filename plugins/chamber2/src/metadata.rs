use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Chamber2",
    "rschm2",
    &[
        Parameter::new("Delay", 0.34),
        Parameter::new("Regen", 0.31),
        Parameter::new("Thick", 0.28),
        Parameter::new("Wet", 0.25),
    ],
);
