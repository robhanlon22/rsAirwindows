use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Melt",
    "rsmelt",
    &[
        Parameter::new("Depth", 0.25),
        Parameter::new("Range", 0.75),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
