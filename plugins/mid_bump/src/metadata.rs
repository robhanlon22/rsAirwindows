use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "MidBump",
    &[
        Parameter::percent("High", 0.0),
        Parameter::percent("High Frequency", 0.5),
        Parameter::percent("High Q", 0.5),
        Parameter::percent("Mid", 0.0),
        Parameter::percent("Mid Frequency", 0.5),
        Parameter::percent("Mid Q", 0.5),
        Parameter::percent("Low", 0.0),
        Parameter::percent("Low Frequency", 0.5),
        Parameter::percent("Low Q", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<48000>, 48);
