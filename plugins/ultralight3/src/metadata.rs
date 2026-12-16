use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Ultralight3",
    "rsutl3",
    &[
        Parameter::new("Damping", 0.3).curve(|x| (x * 9.99).trunc()),
        Parameter::new("UnSolid", 0.0).curve(|x| (x * 4.99).trunc()),
        Parameter::new("UnReflc", 0.0).curve(|x| (x * 4.99).trunc()),
        Parameter::new("Predlay", 0.0).curve(|x| (x * 998.0).trunc()),
        Parameter::new("Dry/Wet", 0.5),
        Parameter::new("Frnt/Bk", 0.0),
        Parameter::new("Bot/Top", 0.0),
        Parameter::new("Distnce", 0.0),
    ],
);
