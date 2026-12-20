use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Desk4",
    &[
        Parameter::percent("Overdrive", 0.27),
        Parameter::percent("High Choke", 0.18),
        Parameter::percent("Power Sag", 0.26),
        Parameter::percent("Frequency", 0.54),
        Parameter::new("Output Trim", 0.84).decibels(),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
