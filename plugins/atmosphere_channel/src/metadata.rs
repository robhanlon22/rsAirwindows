use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "AtmosphereChannel",
    &[Parameter::new("Input", 1.0).decibels()],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
