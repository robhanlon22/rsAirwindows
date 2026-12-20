use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "MultiBandDistortion",
    &[
        Parameter::percent("Frequency", 0.5),
        Parameter::new("High Gain", 0.0)
            .linear(0.0, 48.0)
            .unit("dB"),
        Parameter::new("Low Gain", 0.0).linear(0.0, 48.0).unit("dB"),
        Parameter::percent("High Hardness", 0.0),
        Parameter::percent("Low Hardness", 0.0),
        Parameter::percent("High Matrix", 1.0),
        Parameter::percent("Low Matrix", 1.0),
        Parameter::percent("Stable", 1.0),
        Parameter::new("Output", 0.75)
            .curve(|x| (x - 1.0) * 48.0)
            .unit("dB"),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
