use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Bite",
    "rsbite",
    &[
        Parameter::new("Bite", 0.5).linear(-1.0, 1.0),
        Parameter::new("Output Level", 1.0),
    ],
)
.with_latency(4);
