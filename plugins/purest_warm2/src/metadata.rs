use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PurestWarm2",
    &[
        Parameter::percent("Positive Mix", 0.0),
        Parameter::percent("Negative Mix", 0.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<96000>, 48);
