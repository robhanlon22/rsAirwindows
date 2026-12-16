use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ButterComp",
    "rsbtcp",
    &[
        Parameter::new("Compress", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
