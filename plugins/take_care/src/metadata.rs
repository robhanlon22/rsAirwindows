use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "TakeCare",
    &[
        Parameter::percent("Speed", 0.15),
        Parameter::percent("Randomness", 0.5),
        Parameter::percent("Depth", 0.5),
        Parameter::percent("Feedback", 0.5),
        Parameter::percent("Rate Reduction", 0.5),
        Parameter::percent("Buffer", 0.5),
        Parameter::new("Output", 1.0).decibels(),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
