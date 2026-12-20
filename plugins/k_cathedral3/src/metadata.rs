use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "kCathedral3",
    &[
        Parameter::new("Operating Level", 0.5)
            .short("Level")
            .linear(70.0, 140.0)
            .unit("dB"),
        Parameter::percent("Feedback", 0.5),
        Parameter::percent("Rate Reduction", 1.0),
        Parameter::percent("Predelay", 0.0),
        Parameter::percent("Wetness", 0.25),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
