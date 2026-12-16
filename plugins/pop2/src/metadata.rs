use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Pop2",
    "rspopd",
    &[
        Parameter::new("Compres", 0.5),
        Parameter::new("Attack", 0.5),
        Parameter::new("Release", 0.5),
        Parameter::new("Drive", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
)
.with_latency(1);
