use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BezEQ2",
    &[
        Parameter::percent("Treble", 0.5),
        Parameter::percent("Upper Crossover", 0.75).short("Upper Split"),
        Parameter::percent("Mid", 0.5),
        Parameter::percent("Lower Crossover", 0.25).short("Lower Split"),
        Parameter::percent("Bass", 0.5),
    ],
)
.with_rate_dependent_latency(
    airwindows_dsp::resample::latency_with_lookahead::<44100, 4094>,
    4094,
);
