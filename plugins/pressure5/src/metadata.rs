use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Pressure5",
    "rsprs5",
    &[
        Parameter::new("Pressre", 0.0),
        Parameter::new("Speed", 0.25),
        Parameter::new("Mewines", 1.0),
        Parameter::new("PawClaw", 0.5),
        Parameter::new("Output", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
)
.with_latency(1);
