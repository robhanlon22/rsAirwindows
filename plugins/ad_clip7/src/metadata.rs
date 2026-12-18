use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&["Normal", "Gain Match", "Clip Only"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ADClip7",
    &[
        Parameter::new("Boost", 0.0).linear(0.0, 18.0).unit("dB"),
        Parameter::percent("Soften", 0.5),
        Parameter::percent("Enhance", 0.5),
        Parameter::new("Mode", 0.0).menu(MODES),
    ],
);
