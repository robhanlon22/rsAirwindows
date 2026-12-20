use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::mono(
    "SoftGateMono",
    &[
        Parameter::percent("Bright Threshold", 0.5).short("Bright Thresh"),
        Parameter::percent("Darken Speed", 0.5),
        Parameter::percent("Base Silence", 0.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::Detector::aligned_latency, 0);
