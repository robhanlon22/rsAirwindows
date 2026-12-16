use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Air4",
    "rsaiyu",
    &[
        Parameter::new("Air", 0.5),
        Parameter::new("Gnd", 0.5),
        Parameter::new("DarkF", 0.52),
        Parameter::new("Ratio", 0.0),
    ],
);
