use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Creature",
    "rscrea",
    &[
        Parameter::new("Drive", 0.26),
        Parameter::new("Depth", 0.26),
        Parameter::new("Inv/Wet", 1.0),
    ],
);
