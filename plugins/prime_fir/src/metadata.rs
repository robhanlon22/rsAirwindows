use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PrimeFIR",
    &[
        Parameter::percent("Frequency", 1.0),
        Parameter::percent("Window", 0.5),
        Parameter::percent("Prime", 0.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
