use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "AngleEQ",
    &[
        Parameter::percent("High", 0.5),
        Parameter::percent("Mid", 0.4),
        Parameter::percent("Low", 0.5),
        Parameter::percent("High Frequency", 0.8),
        Parameter::percent("High Mid Frequency", 0.8).short("High Mid Freq"),
        Parameter::percent("Low Mid Frequency", 0.2).short("Low Mid Freq"),
        Parameter::percent("Low Frequency", 0.2),
        Parameter::new("Invert/Dry/Wet", 1.0).bipolar_percent(),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
