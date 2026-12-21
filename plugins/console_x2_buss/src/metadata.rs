use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ConsoleX2Buss",
    &[
        Parameter::percent("High", 0.5),
        Parameter::percent("High Mid", 0.5),
        Parameter::percent("Low Mid", 0.5),
        Parameter::percent("Bass", 0.5),
        Parameter::percent("High Frequency", 0.5),
        Parameter::percent("High Mid Frequency", 0.5).short("High Mid Freq"),
        Parameter::percent("Low Mid Frequency", 0.5).short("Low Mid Freq"),
        Parameter::percent("Bass Frequency", 0.5),
        Parameter::percent("Threshold", 1.0),
        Parameter::new("Pan", 0.5).bipolar_percent(),
        Parameter::percent("Fader", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<96000>, 47);
