use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BezEQ3",
    &[
        Parameter::percent("High", 0.5),
        Parameter::percent("High Mid", 0.5),
        Parameter::percent("Low Mid", 0.5),
        Parameter::percent("Bass", 0.5),
        Parameter::percent("High Frequency", 0.5),
        Parameter::percent("High Mid Frequency", 0.5).short("High Mid Freq"),
        Parameter::percent("Low Mid Frequency", 0.5).short("Low Mid Freq"),
        Parameter::percent("Bass Frequency", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
