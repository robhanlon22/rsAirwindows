use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ConsoleR",
    &[
        Parameter::new("Channel/Bus", 0.0).bipolar_percent(),
        Parameter::percent("Smooth", 0.5),
        Parameter::percent("Highpass", 0.0),
        Parameter::percent("Drive", 0.1),
        Parameter::percent("Compression", 0.0),
        Parameter::percent("Attack", 0.382),
        Parameter::percent("Release", 0.618),
        Parameter::percent("High", 0.0),
        Parameter::percent("High Frequency", 0.5),
        Parameter::percent("High Q", 0.5),
        Parameter::percent("Mid", 0.0),
        Parameter::percent("Mid Frequency", 0.5),
        Parameter::percent("Mid Q", 0.5),
        Parameter::percent("Low", 0.0),
        Parameter::percent("Low Frequency", 0.5),
        Parameter::percent("Low Q", 0.5),
        Parameter::new("Pan", 0.5).bipolar_percent(),
        Parameter::percent("Fader", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<48000>, 48);
