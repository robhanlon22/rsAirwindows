use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "kRockstar",
    "rskrok",
    &[
        Parameter::new("Regen", 0.5),
        Parameter::new("Positin", 1.0),
        Parameter::new("DownRez", 1.0),
        Parameter::new("Dry/Wet", 0.5),
    ],
);
