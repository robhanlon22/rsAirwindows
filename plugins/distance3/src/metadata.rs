use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Distance3",
    &[
        Parameter::percent("Distance", 0.5),
        Parameter::new("Operating Level", 0.5)
            .short("Level")
            .linear(70.0, 140.0)
            .unit("dB"),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
