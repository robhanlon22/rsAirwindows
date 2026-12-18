use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Pop2",
    &[
        Parameter::percent("Compression", 0.5),
        Parameter::percent("Attack", 0.5),
        Parameter::percent("Release", 0.5),
        Parameter::percent("Drive", 0.5),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_latency(1);
