use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PearEQ",
    &[
        Parameter::percent("High", 0.5),
        Parameter::percent("High Mid", 0.5),
        Parameter::percent("Mid", 0.5),
        Parameter::percent("Low Mid", 0.5),
        Parameter::percent("Bass", 0.5),
        Parameter::percent("Sub", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
