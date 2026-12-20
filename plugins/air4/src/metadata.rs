use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Air4",
    &[
        Parameter::percent("Air", 0.5),
        Parameter::percent("Ground", 0.5),
        Parameter::percent("Slew Limit", 0.52),
        Parameter::percent("Slew Mix", 0.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
