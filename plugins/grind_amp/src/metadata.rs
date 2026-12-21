use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "GrindAmp",
    &[
        Parameter::percent("Gain", 0.5),
        Parameter::percent("Tone", 0.5),
        Parameter::percent("Output", 0.8),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<96000>, 47);
