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
.with_latency(4094);
