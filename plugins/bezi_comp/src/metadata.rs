use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BeziComp",
    "rsbzcp",
    &[
        Parameter::new("Comp", 0.5),
        Parameter::new("Speed", 0.5),
        Parameter::new("Dry/Wet", 0.5),
    ],
)
.with_latency(1);
