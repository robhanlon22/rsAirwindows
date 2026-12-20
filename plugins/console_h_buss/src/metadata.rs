use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ConsoleHBuss",
    &[
        Parameter::percent("High", 0.5),
        Parameter::percent("Mid", 0.5),
        Parameter::percent("Low", 0.5),
        Parameter::percent("Threshold", 1.0),
        Parameter::percent("Lowpass", 1.0),
        Parameter::percent("Highpass", 0.0),
        Parameter::new("Pan", 0.5).bipolar_percent(),
        Parameter::percent("Fader", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<96000>, 47);
