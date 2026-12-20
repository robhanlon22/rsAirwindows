use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Isolator3",
    &[
        Parameter::percent("Isolation", 0.5),
        Parameter::percent("Q", 0.0),
    ],
)
.with_rate_dependent_latency(
    airwindows_dsp::resample::latency_with_lookahead::<44100, 1>,
    1,
);
