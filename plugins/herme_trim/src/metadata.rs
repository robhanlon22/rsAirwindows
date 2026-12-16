use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "HermeTrim",
    "rshmtr",
    &[
        Parameter::new("Left", 0.5).linear(-1.5, 1.5).unit("dB"),
        Parameter::new("Right", 0.5).linear(-1.5, 1.5).unit("dB"),
        Parameter::new("Mid", 0.5).linear(-1.5, 1.5).unit("dB"),
        Parameter::new("Side", 0.5).linear(-1.5, 1.5).unit("dB"),
        Parameter::new("Master", 0.5).linear(-1.5, 1.5).unit("dB"),
    ],
);
