use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "kRockstar2",
    "rskro2",
    &[
        Parameter::new("Regen", 0.5),
        Parameter::new("Positin", 0.75),
        Parameter::new("DownRez", 1.0),
        Parameter::new("Distnce", 0.25),
        Parameter::new("Dry/Wet", 0.5),
    ],
);
