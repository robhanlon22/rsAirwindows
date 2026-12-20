use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BassDrive",
    &[
        Parameter::percent("Presence", 0.5),
        Parameter::percent("High", 0.5),
        Parameter::percent("Mid", 0.5),
        Parameter::percent("Low", 0.5),
        Parameter::percent("Drive", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
