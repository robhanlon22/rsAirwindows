use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "kRockstar2",
    &[
        Parameter::percent("Feedback", 0.5),
        Parameter::percent("Position", 0.75),
        Parameter::percent("Rate Reduction", 1.0),
        Parameter::percent("Distance", 0.25),
        Parameter::percent("Dry/Wet", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<48000>, 48);
