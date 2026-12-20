use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "HipCrush",
    &[
        Parameter::new("High Frequency", 0.5)
            .curve(|x| x.powf(3.0) * 16_000.0 + 1_000.0)
            .unit("Hz"),
        Parameter::percent("High", 0.0),
        Parameter::percent("High Crush", 0.5),
        Parameter::new("Mid Frequency", 0.5)
            .curve(|x| x.powf(3.0) * 7_000.0 + 300.0)
            .unit("Hz"),
        Parameter::percent("Mid", 0.0),
        Parameter::percent("Mid Crush", 0.5),
        Parameter::new("Low Frequency", 0.5)
            .curve(|x| x.powf(3.0) * 3_000.0 + 20.0)
            .unit("Hz"),
        Parameter::percent("Low", 0.0),
        Parameter::percent("Low Crush", 0.5),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<96000>, 48);
