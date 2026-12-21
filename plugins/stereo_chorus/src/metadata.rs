use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "StereoChorus",
    &[
        Parameter::percent("Speed", 0.0),
        Parameter::percent("Depth", 0.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::full_window_latency, 0);
