use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::mono(
    "PyewacketMono",
    &[
        Parameter::new("Input Gain", 0.5)
            .linear(-12.0, 12.0)
            .unit("dB"),
        Parameter::percent("Release", 0.5),
        Parameter::new("Output Gain", 0.5)
            .linear(-12.0, 12.0)
            .unit("dB"),
    ],
);
