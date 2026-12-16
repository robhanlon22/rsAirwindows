use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "HipCrush",
    "rshpch",
    &[
        Parameter::new("Hi Freq", 0.5).unit("High"),
        Parameter::new("High", 0.0),
        Parameter::new("HiCrush", 0.5),
        Parameter::new("MidFreq", 0.5).unit("Mid"),
        Parameter::new("Mid", 0.0),
        Parameter::new("MdCrush", 0.5),
        Parameter::new("Lo Freq", 0.5).unit("Low"),
        Parameter::new("Low", 0.0),
        Parameter::new("LoCrush", 0.5),
        Parameter::new("Dry/Wet", 1.0).unit("Wet"),
    ],
);
