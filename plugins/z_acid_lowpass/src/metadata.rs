use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ZAcidLowpass",
    "rszacd",
    &[
        Parameter::new("Cutoff", 0.5),
        Parameter::new("Over", 0.0),
        Parameter::new("Under", 1.0),
        Parameter::new("Meltdwn", 0.0),
        Parameter::new("Drive", 0.1),
        Parameter::new("Output", 1.0),
    ],
);
