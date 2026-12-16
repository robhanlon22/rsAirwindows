use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DeCrackle",
    "rsdcrk",
    &[
        Parameter::new("Filter", 0.5),
        Parameter::new("Window", 0.5),
        Parameter::new("Thresld", 0.5),
        Parameter::new("Surface", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
