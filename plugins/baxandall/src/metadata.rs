use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Baxandall",
    "rsbaxa",
    &[
        Parameter::new("Treble", 0.5).linear(-15.0, 15.0).unit("dB"),
        Parameter::new("Bass", 0.5).linear(-15.0, 15.0).unit("dB"),
        Parameter::new("Output", 0.5).linear(-15.0, 15.0).unit("dB"),
    ],
);
