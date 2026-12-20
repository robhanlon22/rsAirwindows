use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BezEQ",
    &[
        Parameter::percent("Treble", 0.5),
        Parameter::percent("Upper Crossover", 0.618).short("Upper Split"),
        Parameter::percent("Mid", 0.5),
        Parameter::percent("Lower Crossover", 0.382).short("Lower Split"),
        Parameter::percent("Bass", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
