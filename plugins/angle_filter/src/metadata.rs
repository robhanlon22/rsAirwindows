use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "AngleFilter",
    "rsangf",
    &[
        Parameter::new("Freq", 0.5),
        Parameter::new("Hard", 0.5),
        Parameter::new("Reso", 0.0),
        Parameter::new("Poles", 0.5),
    ],
);
