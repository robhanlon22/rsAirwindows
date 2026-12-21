use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "StoneFireComp",
    &[
        Parameter::percent("Fire Threshold", 1.0),
        Parameter::percent("Fire Attack", 0.5),
        Parameter::percent("Fire Release", 0.5),
        Parameter::percent("Fire Level", 0.5),
        Parameter::percent("Stone Threshold", 1.0).short("Stone Thresh"),
        Parameter::percent("Stone Attack", 0.5),
        Parameter::percent("Stone Release", 0.5),
        Parameter::percent("Stone Level", 0.5),
        Parameter::percent("Crossover", 0.5),
        Parameter::percent("Ratio", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::full_window_latency, 0);
