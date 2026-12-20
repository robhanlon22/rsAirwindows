use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "CrickBass",
    &[
        Parameter::percent("Drive", 0.5),
        Parameter::percent("Tone", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<96000>, 48);
