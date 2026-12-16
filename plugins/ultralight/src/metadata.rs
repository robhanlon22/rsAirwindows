use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Ultralight",
    "rsultl",
    &[
        Parameter::new("RT60", 0.65).curve(|x| (x * 9.99).trunc()),
        Parameter::new("Furnish", 0.75).curve(|x| (x * 4.99).trunc()),
        Parameter::new("SolidWl", 0.75).curve(|x| (x * 4.99).trunc()),
        Parameter::new("ReflcWl", 0.75).curve(|x| (x * 4.99).trunc()),
        Parameter::new("Predlay", 0.54).curve(|x| (x * 64.0 * x * 64.0).trunc()),
        Parameter::new("Dry/Wet", 0.5),
        Parameter::new("Distnce", 0.0),
    ],
);
