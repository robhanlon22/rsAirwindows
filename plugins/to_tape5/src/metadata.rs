use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ToTape5",
    &[
        Parameter::percent("Louder", 0.25),
        Parameter::percent("Softer", 0.0),
        Parameter::percent("Fatter", 0.0),
        Parameter::percent("Flutter", 0.0),
        Parameter::new("Output", 1.0).decibels(),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
