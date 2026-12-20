use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Edge",
    &[
        Parameter::percent("Gain", 0.1),
        Parameter::percent("Lowpass", 1.0),
        Parameter::percent("Highpass", 0.0),
        Parameter::new("Output", 1.0).decibels(),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
