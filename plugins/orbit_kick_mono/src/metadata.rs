use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::mono(
    "OrbitKickMono",
    &[
        Parameter::percent("Drop", 0.5),
        Parameter::percent("Shape", 0.5),
        Parameter::percent("Start", 0.5),
        Parameter::percent("Finish", 0.5),
        Parameter::percent("Threshold", 0.5),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
