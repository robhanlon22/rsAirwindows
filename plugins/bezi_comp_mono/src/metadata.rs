use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::mono(
    "BeziCompMono",
    &[
        Parameter::percent("Compression", 0.5),
        Parameter::percent("Speed", 0.5),
        Parameter::percent("Dry/Wet", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::clip::TimedClipOnly2::latency, 1);
