use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "AngleFilter",
    &[
        Parameter::percent("Frequency", 0.5),
        Parameter::percent("Hardness", 0.5),
        Parameter::percent("Resonance", 0.0),
        Parameter::new("Stages", 0.5)
            .curve(|x| (x * 32.0).ceil())
            .unit("stages"),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
