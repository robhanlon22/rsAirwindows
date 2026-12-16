use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&["Normal", "Atten", "Clips"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ADClip7",
    "rsadcr",
    &[
        Parameter::new("Boost", 0.0).linear(0.0, 18.0).unit("dB"),
        Parameter::new("Soften", 0.5),
        Parameter::new("Enhance", 0.5),
        Parameter::new("Mode", 0.0).menu(MODES),
    ],
);
