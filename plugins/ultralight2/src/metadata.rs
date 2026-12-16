use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Ultralight2",
    "rsutl2",
    &[
        Parameter::new("Damping", 0.65).curve(|x| (x * 9.99).trunc()),
        Parameter::new("UnSolid", 0.75).curve(|x| (x * 4.99).trunc()),
        Parameter::new("UnReflc", 0.75).curve(|x| (x * 4.99).trunc()),
        Parameter::new("Predlay", 0.54).curve(|x| (x * 998.0).trunc()),
        Parameter::new("Dry/Wet", 0.5),
        Parameter::new("Distnce", 0.0),
    ],
);
