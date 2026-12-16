use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "EveryTrim",
    "rsevtr",
    &[
        Parameter::new("Left", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Right", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Mid", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Side", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Master", 0.5).linear(-12.0, 12.0).unit("dB"),
    ],
);
