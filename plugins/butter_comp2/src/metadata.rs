use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ButterComp2",
    &[
        Parameter::new("Compression", 0.0)
            .linear(0.0, 14.0)
            .unit("dB"),
        Parameter::new("Output", 0.5).gain_db(2.0, 1.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
