use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Huge",
    &[
        Parameter::new("Input Drive", 0.2).decibels(),
        Parameter::new("Slew Threshold", 0.2).linear(0.05, 0.10),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
