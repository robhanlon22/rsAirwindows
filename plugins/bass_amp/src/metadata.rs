use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BassAmp",
    &[
        Parameter::percent("High", 0.75),
        Parameter::percent("Dry", 0.0),
        Parameter::percent("Dub", 0.75),
        Parameter::percent("Sub", 0.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
