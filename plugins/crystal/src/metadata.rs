use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Crystal",
    &[
        Parameter::percent("Hardness", 0.7),
        Parameter::percent("Personality", 1.0),
        Parameter::new("Drive", 0.333).linear(0.0, 3.0),
        Parameter::new("Output", 1.0).decibels(),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
