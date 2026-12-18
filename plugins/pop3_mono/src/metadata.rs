use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::mono(
    "Pop3Mono",
    &[
        Parameter::percent("Compressor Threshold", 1.0).short("Comp Threshold"),
        Parameter::percent("Compressor Ratio", 0.5).short("Comp Ratio"),
        Parameter::percent("Compressor Attack", 0.5).short("Comp Attack"),
        Parameter::percent("Compressor Release", 0.5).short("Comp Release"),
        Parameter::percent("Gate Threshold", 0.0),
        Parameter::percent("Gate Ratio", 0.5),
        Parameter::percent("Gate Sustain", 0.5),
        Parameter::percent("Gate Release", 0.5),
    ],
);
