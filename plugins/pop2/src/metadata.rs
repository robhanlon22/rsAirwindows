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
.with_rate_dependent_latency(airwindows_dsp::clip::lookahead_latency, 1);
