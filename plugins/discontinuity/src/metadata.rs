use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Discontinuity",
    &[Parameter::new("Operating Level", 0.5)
        .short("Level")
        .linear(70.0, 140.0)
        .unit("dB")],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
