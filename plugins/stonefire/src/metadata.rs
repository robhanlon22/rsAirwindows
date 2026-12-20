use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Stonefire",
    &[
        Parameter::percent("Air", 0.5),
        Parameter::percent("Fire", 0.5),
        Parameter::percent("Stone", 0.5),
        Parameter::percent("Crossover", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
