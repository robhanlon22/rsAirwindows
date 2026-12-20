use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Weight",
    &[
        Parameter::new("Frequency", 0.5)
            .linear(20.0, 120.0)
            .unit("Hz"),
        Parameter::percent("Weight", 0.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
