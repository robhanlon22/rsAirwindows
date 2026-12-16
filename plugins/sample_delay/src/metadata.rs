use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SampleDelay",
    "rssapd",
    &[
        Parameter::new("ms", 0.0).linear(0.0, 100.0).unit("ms"),
        Parameter::new("Samples", 0.0)
            .linear(0.0, 10.0)
            .unit("samples"),
        Parameter::new("Subsamp", 0.0),
        Parameter::new("Inv/Wet", 1.0).linear(-1.0, 1.0),
    ],
);
