use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Holt2",
    &[
        Parameter::percent("Frequency", 1.0),
        Parameter::percent("Resonance", 0.5),
        Parameter::new("Poles", 1.0).linear(0.0, 8.0).unit("poles"),
        Parameter::new("Output", 1.0).decibels(),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
