use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Verbity",
    &[
        Parameter::percent("Size", 0.25),
        Parameter::percent("Decay", 0.0),
        Parameter::percent("Darkness", 0.25),
        Parameter::percent("Wetness", 0.25),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
