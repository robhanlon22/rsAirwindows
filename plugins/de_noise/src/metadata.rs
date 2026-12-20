use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DeNoise",
    &[
        Parameter::percent("High", 0.0),
        Parameter::percent("High Mid", 0.0),
        Parameter::percent("Mid", 0.0),
        Parameter::percent("Low Mid", 0.0),
        Parameter::percent("Bass", 0.0),
        Parameter::percent("Sub", 0.0),
        Parameter::percent("Speed", 0.25),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
