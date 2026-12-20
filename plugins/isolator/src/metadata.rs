use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Isolator",
    &[
        Parameter::percent("Frequency", 1.0),
        Parameter::percent("High", 0.0),
        Parameter::percent("Low", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
