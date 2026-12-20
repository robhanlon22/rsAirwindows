use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Tube2",
    &[
        Parameter::percent("Input", 0.5),
        Parameter::percent("Tube", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<96000>, 48);
