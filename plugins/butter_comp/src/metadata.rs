use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ButterComp",
    &[
        Parameter::new("Compression", 0.0)
            .linear(0.0, 14.0)
            .unit("dB"),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
