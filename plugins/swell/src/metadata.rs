use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Swell",
    &[
        Parameter::percent("Threshold", 0.9),
        Parameter::percent("Swell", 0.5),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::Detector::aligned_latency, 0);
