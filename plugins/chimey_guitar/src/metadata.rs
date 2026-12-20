use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ChimeyGuitar",
    &[
        Parameter::percent("Compression", 0.5),
        Parameter::percent("Presence", 0.8),
        Parameter::percent("High", 0.7),
        Parameter::percent("Mid", 0.5),
        Parameter::percent("Low", 0.7),
        Parameter::percent("Sub", 0.4),
        Parameter::percent("High Speaker", 0.8),
        Parameter::percent("Low Speaker", 0.4),
        Parameter::percent("Speed", 0.3),
        Parameter::new("Output", 1.0).decibels(),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
