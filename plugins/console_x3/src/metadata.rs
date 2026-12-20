use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ConsoleX3",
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
        Parameter::percent("Attack", 0.382),
        Parameter::percent("Release", 0.618),
        Parameter::new("Expansion/Compression", 1.0)
            .short("Expand/Comp")
            .bipolar_percent(),
        Parameter::percent("Input", 0.5),
        Parameter::new("Channel/Bus", 0.0).bipolar_percent(),
        Parameter::percent("Smooth", 0.5),
        Parameter::percent("Tape Drive", 0.0),
        Parameter::percent("Lowpass", 1.0),
        Parameter::percent("Lowpass Depth", 0.0),
        Parameter::percent("Highpass", 0.0),
        Parameter::percent("Highpass Depth", 0.0),
        Parameter::new("Pan", 0.5).bipolar_percent(),
        Parameter::percent("Fader", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<96000>, 47);
