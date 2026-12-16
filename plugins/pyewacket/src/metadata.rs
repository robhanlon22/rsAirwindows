use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Pyewacket",
    "rspyew",
    &[
        Parameter::new("Input Gain", 0.5)
            .linear(-12.0, 12.0)
            .unit("dB"),
        Parameter::new("Release", 0.5),
        Parameter::new("Output Gain", 0.5)
            .linear(-12.0, 12.0)
            .unit("dB"),
    ],
);
