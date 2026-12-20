use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Silken",
    &[
        Parameter::percent("Silken", 0.0),
        Parameter::percent("Frequency", 0.5),
        Parameter::percent("Window", 0.5),
    ],
)
.with_rate_dependent_latency(
    airwindows_dsp::sinc::silken_latency,
    airwindows_dsp::sinc::silken_latency(44100.),
);
