use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PointyGuitar",
    &[
        Parameter::percent("Drive", 0.6),
        Parameter::percent("Presence", 0.5),
        Parameter::percent("High", 0.8),
        Parameter::percent("Mid", 0.6),
        Parameter::percent("Low", 0.4),
        Parameter::percent("Sub", 0.5),
        Parameter::percent("High Speaker", 0.7),
        Parameter::percent("Low Speaker", 0.4),
        Parameter::percent("Gate", 0.0),
        Parameter::new("Output", 0.7).decibels(),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
